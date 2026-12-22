/* The AION v0.1 runtime for hosted targets. The driver embeds this file and
 * compiles it into every executable. Its functions are declared in
 * crates/aion-codegen/src/llvm.rs; keep the two in step. */

#include <inttypes.h>
#include <math.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

#ifdef _WIN32
#define WIN32_LEAN_AND_MEAN
/* `GetCurrentThreadStackLimits` needs Windows 8. */
#ifndef _WIN32_WINNT
#define _WIN32_WINNT 0x0602
#endif
#include <fcntl.h>
#include <io.h>
#include <windows.h>
#else
#include <sys/resource.h>
#endif

void aion_rt_print_int(int64_t value) {
    printf("%" PRId64 "\n", value);
}

void aion_rt_print_uint(uint64_t value) {
    printf("%" PRIu64 "\n", value);
}

/* Enough for any `float`: a sign, 17 digits, a point and "e-324", or up to four
 * zeros after "0." instead of the exponent. */
enum { FLOAT_TEXT_SIZE = 32 };

/* Writes the shortest decimal that reads back as the same value, without a NUL,
 * and returns its length. */
static int format_float(double value, char *out) {
    if (isnan(value)) {
        memcpy(out, "nan", 3);
        return 3;
    }
    if (isinf(value)) {
        memcpy(out, value < 0 ? "-inf" : "inf", 4);
        return value < 0 ? 4 : 3;
    }

    /* "-d.dddde-ddd": 17 digits always suffice for a double. */
    char text[32];
    int precision = 0;
    do {
        snprintf(text, sizeof text, "%.*e", precision, value);
    } while (strtod(text, NULL) != value && ++precision < 17);

    char digits[18];
    int count = 0;
    int length = 0;
    const char *cursor = text;
    if (*cursor == '-') {
        out[length++] = '-';
        cursor++;
    }
    for (; *cursor != 'e'; cursor++) {
        if (*cursor >= '0' && *cursor <= '9') {
            digits[count++] = *cursor;
        }
    }
    int exponent = atoi(cursor + 1);

    if (exponent < -5 || exponent > 15) {
        out[length++] = digits[0];
        if (count > 1) {
            out[length++] = '.';
            memcpy(out + length, digits + 1, (size_t)count - 1);
            length += count - 1;
        }
        return length + snprintf(out + length, (size_t)(FLOAT_TEXT_SIZE - length), "e%d", exponent);
    }
    if (exponent < 0) {
        out[length++] = '0';
        out[length++] = '.';
        for (int i = -1; i > exponent; i--) {
            out[length++] = '0';
        }
        memcpy(out + length, digits, (size_t)count);
        return length + count;
    }
    for (int i = 0; i <= exponent || i < count; i++) {
        if (i == exponent + 1) {
            out[length++] = '.';
        }
        out[length++] = i < count ? digits[i] : '0';
    }
    if (count <= exponent + 1) {
        out[length++] = '.';
        out[length++] = '0';
    }
    return length;
}

void aion_rt_print_float(double value) {
    char text[FLOAT_TEXT_SIZE];
    fwrite(text, 1, (size_t)format_float(value, text), stdout);
    putchar('\n');
}

void aion_rt_print_bool(int32_t value) {
    puts(value ? "true" : "false");
}

/* The remainder that goes with rounding down, with the sign of `right`. */
double aion_rt_floor_rem(double left, double right) {
    double rest = fmod(left, right);
    if (rest == 0) {
        return copysign(0, right);
    }
    return (rest < 0) != (right < 0) ? rest + right : rest;
}

/* The quotient rounded down. Dividing first could round it up: 1.0 / 0.1 is 10.0,
 * though ten times the `float` 0.1 is slightly more than one. This gives the same
 * results as Python. */
double aion_rt_floor_div(double left, double right) {
    if (right == 0) {
        return left / right;
    }
    double rest = fmod(left, right);
    double quotient = (left - rest) / right;
    if (rest != 0 && (rest < 0) != (right < 0)) {
        quotient -= 1;
    }
    if (quotient == 0) {
        return copysign(0, left / right);
    }
    /* A whole number, but for the rounding of the division. */
    double whole = floor(quotient);
    return quotient - whole > 0.5 ? whole + 1 : whole;
}

_Noreturn void aion_rt_panic(const char *message, int64_t length) {
    fflush(stdout);
    fputs("panic: ", stderr);
    fwrite(message, 1, (size_t)length, stderr);
    fputc('\n', stderr);
    /* Panics do not unwind and run no cleanup. */
    _Exit(101);
}

/* An immutable string, shared by counted references. The compiler lays out
 * literals the same way, in read-only memory and with a negative count.
 * Counts are not atomic, as the language has no threads yet. */
typedef struct {
    int64_t references;
    int64_t length;
    int64_t capacity;
    /* May contain NUL bytes and does not end with one. */
    char bytes[];
} AionString;

/* Far below the address space, so that sizes can be added and doubled safely. */
static const int64_t MAX_STRING_LENGTH = PTRDIFF_MAX / 4;

#ifdef AION_RT_CHECK_LEAKS
/* How many strings and lists are allocated. Tests check that it ends at zero. */
static int64_t objects_in_use = 0;
#define COUNT_OBJECT(change) (objects_in_use += (change))
#else
#define COUNT_OBJECT(change) ((void)0)
#endif

/* Allocates a string, or resizes one that has a single reference. */
static AionString *allocate(AionString *string, int64_t capacity) {
    AionString *result = realloc(string, sizeof(AionString) + (size_t)capacity);
    if (result == NULL) {
        static const char message[] = "out of memory";
        aion_rt_panic(message, sizeof message - 1);
    }
    result->capacity = capacity;
    return result;
}

static AionString *new_string(const char *bytes, int64_t length, int64_t capacity) {
    AionString *string = allocate(NULL, capacity);
    string->references = 1;
    string->length = length;
    memcpy(string->bytes, bytes, (size_t)length);
    COUNT_OBJECT(1);
    return string;
}

/* Every function below takes over the references it is given, except `retain`,
 * which adds one, and returns a new reference. */

/* Accepts NULL, which the unused parts of an enum hold. */
void aion_rt_string_retain(AionString *string) {
    if (string != NULL && string->references > 0) {
        string->references++;
    }
}

/* Accepts NULL, which variables also hold before their first value. */
void aion_rt_string_release(AionString *string) {
    if (string == NULL || string->references < 0) {
        return;
    }
    if (--string->references == 0) {
        COUNT_OBJECT(-1);
        free(string);
    }
}

AionString *aion_rt_string_append(AionString *left, AionString *right) {
    if (right->length > MAX_STRING_LENGTH - left->length) {
        static const char message[] = "string is too long";
        aion_rt_panic(message, sizeof message - 1);
    }
    int64_t length = left->length + right->length;

    AionString *result;
    if (left->references == 1) {
        /* Nobody else can see `left` change. Doubling keeps repeated appending
         * linear. */
        result = left;
        if (length > left->capacity) {
            int64_t doubled = left->capacity * 2;
            result = allocate(left, length > doubled ? length : doubled);
        }
    } else {
        result = new_string(left->bytes, left->length, length);
        aion_rt_string_release(left);
    }
    memcpy(result->bytes + result->length, right->bytes, (size_t)right->length);
    result->length = length;
    aion_rt_string_release(right);
    return result;
}

int32_t aion_rt_string_equals(AionString *left, AionString *right) {
    int32_t equal = left->length == right->length &&
                    memcmp(left->bytes, right->bytes, (size_t)left->length) == 0;
    aion_rt_string_release(left);
    aion_rt_string_release(right);
    return equal;
}

AionString *aion_rt_string_from_int(int64_t value) {
    char text[24];
    int length = snprintf(text, sizeof text, "%" PRId64, value);
    return new_string(text, length, length);
}

AionString *aion_rt_string_from_uint(uint64_t value) {
    char text[24];
    int length = snprintf(text, sizeof text, "%" PRIu64, value);
    return new_string(text, length, length);
}

AionString *aion_rt_string_from_float(double value) {
    char text[FLOAT_TEXT_SIZE];
    int length = format_float(value, text);
    return new_string(text, length, length);
}

AionString *aion_rt_string_from_bool(int32_t value) {
    int64_t length = value ? 4 : 5;
    return new_string(value ? "true" : "false", length, length);
}

void aion_rt_print_string(AionString *string) {
    fwrite(string->bytes, 1, (size_t)string->length, stdout);
    putchar('\n');
    aion_rt_string_release(string);
}

/* Where the last error was raised. No code runs between that and the end of a
 * program that does not handle it, so it is always the place of that one. */
static const char *raised_at = NULL;
static int64_t raised_at_length = 0;

void aion_rt_raised(const char *place, int64_t length) {
    raised_at = place;
    raised_at_length = length;
}

/* Ends the program if its `main` returned an error. NULL means there is none. */
void aion_rt_unhandled(AionString *error) {
    if (error == NULL) {
        return;
    }
    fflush(stdout);
    fputs("unhandled error: ", stderr);
    fwrite(error->bytes, 1, (size_t)error->length, stderr);
    fwrite(raised_at, 1, (size_t)raised_at_length, stderr);
    fputc('\n', stderr);
    _Exit(101);
}

/* The string as it is written in a program. */
AionString *aion_rt_string_quote(AionString *string) {
    int64_t escapes = 0;
    for (int64_t i = 0; i < string->length; i++) {
        escapes += string->bytes[i] != 0 && strchr("\"\\{}\n\r\t", string->bytes[i]) != NULL;
        escapes += string->bytes[i] == 0;
    }
    int64_t length = string->length + escapes + 2;
    AionString *result = new_string("\"", 1, length);
    char *out = result->bytes + 1;
    for (int64_t i = 0; i < string->length; i++) {
        char byte = string->bytes[i];
        switch (byte) {
        case '\n': *out++ = '\\'; byte = 'n'; break;
        case '\r': *out++ = '\\'; byte = 'r'; break;
        case '\t': *out++ = '\\'; byte = 't'; break;
        case '\0': *out++ = '\\'; byte = '0'; break;
        case '"': case '\\': case '{': case '}': *out++ = '\\'; break;
        default: break;
        }
        *out++ = byte;
    }
    *out = '"';
    result->length = length;
    aion_rt_string_release(string);
    return result;
}

/* What the compiler tells about a type of element. The functions take the address
 * of one and are NULL if there is nothing to do or no text. */
typedef struct {
    int64_t size;
    void (*retain)(const char *slot);
    void (*release)(const char *slot);
    AionString *(*text)(const char *slot);
} AionElement;

/* A list, shared by counted references like a string. The compiler knows this
 * layout. The elements follow, aligned to 8 bytes, which is enough for all. */
typedef struct AionList {
    int64_t references;
    int64_t length;
    union {
        int64_t capacity;
        /* Once released: the next one to free. */
        struct AionList *next;
    } u;
    const AionElement *element;
} AionList;

_Static_assert(sizeof(AionList) % 8 == 0, "elements must be aligned");

/* All lists without elements begin as this one, which never changes. */
AionList aion_rt_empty_list = {-1, 0, {0}, NULL};

static char *element_at(AionList *list, int64_t index) {
    return (char *)(list + 1) + index * list->element->size;
}

/* Every function below takes over the references it is given, like those for
 * strings. */

void aion_rt_list_retain(AionList *list) {
    if (list != NULL && list->references > 0) {
        list->references++;
    }
}

/* Accepts NULL, like for strings. */
void aion_rt_list_release(AionList *list) {
    /* Lists can be nested without limit, so the ones inside wait here instead of
     * being freed by recursion. */
    static AionList *waiting = NULL;
    static int is_freeing = 0;
    if (list == NULL || list->references < 0 || --list->references > 0) {
        return;
    }
    list->u.next = waiting;
    waiting = list;
    if (is_freeing) {
        return;
    }
    is_freeing = 1;
    while (waiting != NULL) {
        AionList *current = waiting;
        waiting = current->u.next;
        if (current->element->release != NULL) {
            for (int64_t i = 0; i < current->length; i++) {
                current->element->release(element_at(current, i));
            }
        }
        COUNT_OBJECT(-1);
        free(current);
    }
    is_freeing = 0;
}

/* Allocates a list, or resizes one that has a single reference. */
static AionList *allocate_list(AionList *list, const AionElement *element, int64_t capacity) {
    if (capacity > MAX_STRING_LENGTH / element->size) {
        static const char message[] = "list is too long";
        aion_rt_panic(message, sizeof message - 1);
    }
    AionList *result = realloc(list, sizeof(AionList) + (size_t)(capacity * element->size));
    if (result == NULL) {
        static const char message[] = "out of memory";
        aion_rt_panic(message, sizeof message - 1);
    }
    result->u.capacity = capacity;
    return result;
}

static AionList *copy_list(AionList *list, const AionElement *element, int64_t capacity) {
    AionList *copy = allocate_list(NULL, element, capacity);
    COUNT_OBJECT(1);
    copy->references = 1;
    copy->length = list->length;
    copy->element = element;
    memcpy(copy + 1, list + 1, (size_t)(list->length * element->size));
    if (element->retain != NULL) {
        for (int64_t i = 0; i < copy->length; i++) {
            element->retain(element_at(copy, i));
        }
    }
    aion_rt_list_release(list);
    return copy;
}

/* Returns a list with the same elements that nothing else shares. */
AionList *aion_rt_list_own(AionList *list) {
    if (list->references == 1 || list->length == 0) {
        return list;
    }
    return copy_list(list, list->element, list->length);
}

/* Like `own`, and with room for `count` more elements. */
AionList *aion_rt_list_reserve(AionList *list, const AionElement *element, int64_t count) {
    int64_t needed = list->length + count;
    if (list->references != 1) {
        return copy_list(list, element, needed);
    }
    if (needed > list->u.capacity) {
        /* Doubling keeps repeated appending linear. */
        int64_t doubled = list->u.capacity * 2;
        list = allocate_list(list, element, needed > doubled ? needed : doubled);
    }
    return list;
}

AionString *aion_rt_string_from_list(AionList *list) {
    AionString *text = new_string("[", 1, 16);
    for (int64_t i = 0; i < list->length; i++) {
        if (i > 0) {
            text = aion_rt_string_append(text, new_string(", ", 2, 2));
        }
        text = aion_rt_string_append(text, list->element->text(element_at(list, i)));
    }
    aion_rt_list_release(list);
    return aion_rt_string_append(text, new_string("]", 1, 1));
}

/* The lowest address a function's frame may reach. Every function checks it on
 * entry. With threads, each will need its own. */
char *aion_rt_stack_limit = NULL;

/* How much stack the operating system lets the program use from here on. */
static size_t available_stack(const char *here) {
#ifdef _WIN32
    ULONG_PTR low, high;
    GetCurrentThreadStackLimits(&low, &high);
    return (size_t)((ULONG_PTR)here - low);
#else
    (void)here;
    /* An unlimited stack would let endless recursion use up all memory. */
    const size_t most = (size_t)1 << 30;
    struct rlimit limit;
    if (getrlimit(RLIMIT_STACK, &limit) != 0) {
        return (size_t)1 << 20;
    }
    size_t size = limit.rlim_cur < most ? (size_t)limit.rlim_cur : most;
    /* Arguments and environment variables may already fill up to a quarter. */
    return size - size / 4;
#endif
}

/* Runs before the program's `main`. */
void aion_rt_start(void) {
#ifdef _WIN32
    /* Programs write the same bytes everywhere, so "\n" must stay as it is. */
    _setmode(_fileno(stdout), _O_BINARY);
    _setmode(_fileno(stderr), _O_BINARY);
#endif
    char here = 0;
    size_t available = available_stack(&here);
    /* Left for the functions of this file and of the C library. */
    size_t reserve = (size_t)128 << 10;
    if (reserve > available / 2) {
        reserve = available / 2;
    }
    aion_rt_stack_limit = (char *)((uintptr_t)&here - (available - reserve));
}

/* Returns the exit status of a program whose `main` returned. Output that
 * could not be written, for example to a full disk, is a failure. */
int32_t aion_rt_finish(void) {
#ifdef AION_RT_CHECK_LEAKS
    fprintf(stderr, "objects still in use: %" PRId64 "\n", objects_in_use);
#endif
    if (fflush(stdout) != 0 || ferror(stdout)) {
        fputs("error: could not write to standard output\n", stderr);
        return 1;
    }
    return 0;
}
