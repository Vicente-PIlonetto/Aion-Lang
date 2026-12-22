/* The AION v0.1 runtime for hosted targets. The driver embeds this file and
 * compiles it into every executable. Its functions are declared in
 * crates/aion-codegen/src/llvm.rs; keep the two in step. */

#ifdef _WIN32
/* The names of the C standard are not outdated. */
#define _CRT_SECURE_NO_WARNINGS
#endif

#include <errno.h>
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
#include <unistd.h>
#endif

/* Called after what `println` writes. */
void aion_rt_end_line(void) {
    putchar('\n');
}

/* Called after what `print` writes. A terminal shows text only once its line ends or
 * the buffer is written out, so that happens here. */
void aion_rt_show(void) {
    static int is_terminal = -1;
    if (is_terminal < 0) {
#ifdef _WIN32
        is_terminal = _isatty(_fileno(stdout)) != 0;
#else
        is_terminal = isatty(STDOUT_FILENO);
#endif
    }
    if (is_terminal) {
        fflush(stdout);
    }
}

void aion_rt_print_int(int64_t value) {
    printf("%" PRId64, value);
}

void aion_rt_print_uint(uint64_t value) {
    printf("%" PRIu64, value);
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
}

void aion_rt_print_bool(int32_t value) {
    fputs(value ? "true" : "false", stdout);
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

/* Errors of the runtime. A function that failed leaves its error here, and the
 * program takes it right after the call. The result then has no references. */
static AionString *failure = NULL;

AionString *aion_rt_take_error(void) {
    AionString *error = failure;
    failure = NULL;
    return error;
}

static AionString *text_of(const char *text) {
    int64_t length = (int64_t)strlen(text);
    return new_string(text, length, length);
}

/* Fails with `before "value" after`. */
static void fail_about(const char *before, AionString *value, AionString *after) {
    AionString *error = aion_rt_string_append(text_of(before), aion_rt_string_quote(value));
    failure = aion_rt_string_append(error, after);
}

/* Conversions of text to numbers. Spaces and line breaks around the number are
 * ignored, as they come along when reading files and the keyboard. */

static int is_space(char byte) {
    return byte == ' ' || byte == '\t' || byte == '\n' || byte == '\r';
}

static int is_digit(char byte) {
    return byte >= '0' && byte <= '9';
}

static void trim(const char **start, const char **end) {
    while (*start < *end && is_space(**start)) {
        ++*start;
    }
    while (*start < *end && is_space((*end)[-1])) {
        --*end;
    }
}

static void fail_to_convert(AionString *string, const char *type, int64_t type_length) {
    AionString *after = aion_rt_string_append(text_of(" to `"), new_string(type, type_length, type_length));
    fail_about("cannot convert ", string, aion_rt_string_append(after, text_of("`")));
}

/* `max` is unsigned, for `u64`. The result has the bits of the number. */
int64_t aion_rt_int_from_string(AionString *string, int64_t min, uint64_t max, const char *type,
                                int64_t type_length) {
    const char *at = string->bytes;
    const char *end = at + string->length;
    trim(&at, &end);
    int negative = at < end && *at == '-';
    if (at < end && (*at == '-' || *at == '+')) {
        at++;
    }
    /* The distance from zero that is allowed on this side of it. */
    uint64_t limit = negative ? 0 - (uint64_t)min : max;
    uint64_t number = 0;
    int is_valid = at < end;
    for (; is_valid && at < end; at++) {
        uint64_t digit = (uint64_t)(*at - '0');
        is_valid = is_digit(*at) && number <= limit / 10 && digit <= limit - number * 10;
        number = number * 10 + digit;
    }
    if (!is_valid) {
        fail_to_convert(string, type, type_length);
        return 0;
    }
    aion_rt_string_release(string);
    return (int64_t)(negative ? 0 - number : number);
}

/* Takes what `format_float` writes, and what programs do. `strtod` alone would
 * also take hexadecimal numbers and other names. */
double aion_rt_float_from_string(AionString *string) {
    const char *at = string->bytes;
    const char *end = at + string->length;
    trim(&at, &end);
    size_t length = (size_t)(end - at);
    char *text = malloc(length + 1);
    if (text == NULL) {
        static const char message[] = "out of memory";
        aion_rt_panic(message, sizeof message - 1);
    }
    memcpy(text, at, length);
    text[length] = 0;
    const char *digits = *text == '-' || *text == '+' ? text + 1 : text;
    int is_valid = strcmp(digits, "inf") == 0 || strcmp(digits, "nan") == 0 ||
                   (*digits != 0 && strspn(digits, "0123456789.eE+-") == strlen(digits));
    char *rest = text;
    double number = is_valid ? strtod(text, &rest) : 0;
    is_valid = is_valid && rest == text + length;
    free(text);
    if (!is_valid) {
        fail_to_convert(string, "float", 5);
        return 0;
    }
    aion_rt_string_release(string);
    return number;
}

/* The functions of `std.io`, declared in std/io.aion. */

/* Whether bytes are UTF-8, which every string is. */
static int is_utf8(const char *bytes, int64_t length) {
    const unsigned char *at = (const unsigned char *)bytes;
    const unsigned char *end = at + length;
    while (at < end) {
        unsigned char first = *at++;
        if (first < 0x80) {
            continue;
        }
        int more = first >= 0xf0 ? 3 : first >= 0xe0 ? 2 : 1;
        if (first < 0xc2 || first > 0xf4 || end - at < more) {
            return 0;
        }
        /* The second byte also excludes long forms, surrogates and what is above
         * U+10FFFF. */
        unsigned char low = first == 0xe0 ? 0xa0 : first == 0xf0 ? 0x90 : 0x80;
        unsigned char high = first == 0xed ? 0x9f : first == 0xf4 ? 0x8f : 0xbf;
        if (*at < low || *at > high) {
            return 0;
        }
        for (int i = 1; i < more; i++) {
            if ((at[i] & 0xc0) != 0x80) {
                return 0;
            }
        }
        at += more;
    }
    return 1;
}

/* Makes room for at least one more byte in a string with a single reference. */
static AionString *grow(AionString *string) {
    if (string->length < string->capacity) {
        return string;
    }
    if (string->capacity > MAX_STRING_LENGTH / 2) {
        static const char message[] = "string is too long";
        aion_rt_panic(message, sizeof message - 1);
    }
    return allocate(string, string->capacity * 2);
}

AionString *aion_rt_io_read_line(void) {
    /* Even if the output is not a terminal, a question comes before its answer. */
    fflush(stdout);
    AionString *line = new_string("", 0, 64);
    int byte;
    while ((byte = getc(stdin)) != EOF && byte != '\n') {
        line = grow(line);
        line->bytes[line->length++] = (char)byte;
    }
    const char *problem = NULL;
    if (byte == EOF && ferror(stdin)) {
        problem = "cannot read the input";
    } else if (byte == EOF && line->length == 0) {
        problem = "there is no more input";
    } else if (!is_utf8(line->bytes, line->length)) {
        problem = "the input is not UTF-8 text";
    }
    if (problem != NULL) {
        aion_rt_string_release(line);
        failure = text_of(problem);
        return NULL;
    }
    if (byte == '\n' && line->length > 0 && line->bytes[line->length - 1] == '\r') {
        line->length--;
    }
    return line;
}

/* Fails with `cannot read "path": reason`. */
static void fail_with_file(const char *action, AionString *path, const char *reason) {
    fail_about(action, path, aion_rt_string_append(text_of(": "), text_of(reason)));
}

/* Opens a file, or returns NULL with the reason in `reason`. */
static FILE *open_file(AionString *path, const char *mode, const char **reason) {
    if (memchr(path->bytes, 0, (size_t)path->length) != NULL) {
        *reason = "a path cannot contain a zero byte";
        return NULL;
    }
    FILE *file = NULL;
    char *name = malloc((size_t)path->length + 1);
    if (name != NULL) {
        memcpy(name, path->bytes, (size_t)path->length);
        name[path->length] = 0;
#ifdef _WIN32
        /* `fopen` would not read the name as UTF-8. */
        wchar_t wide_mode[3] = {(wchar_t)mode[0], L'b', 0};
        int size = MultiByteToWideChar(CP_UTF8, 0, name, -1, NULL, 0);
        wchar_t *wide = malloc((size_t)size * sizeof(wchar_t));
        if (wide != NULL) {
            MultiByteToWideChar(CP_UTF8, 0, name, -1, wide, size);
            file = _wfopen(wide, wide_mode);
            int error = errno;
            free(wide);
            errno = error;
        }
#else
        file = fopen(name, mode);
#endif
        int error = errno;
        free(name);
        errno = error;
    }
    if (file == NULL) {
        *reason = strerror(errno);
    }
    return file;
}

AionString *aion_rt_io_read_file(AionString *path) {
    const char *reason = NULL;
    AionString *text = NULL;
    FILE *file = open_file(path, "rb", &reason);
    if (file != NULL) {
        text = new_string("", 0, 4096);
        size_t count;
        do {
            text = grow(text);
            count = fread(text->bytes + text->length, 1, (size_t)(text->capacity - text->length), file);
            text->length += (int64_t)count;
        } while (count > 0);
        if (ferror(file)) {
            reason = strerror(errno);
        } else if (!is_utf8(text->bytes, text->length)) {
            reason = "it is not UTF-8 text";
        }
        fclose(file);
    }
    if (reason != NULL) {
        aion_rt_string_release(text);
        fail_with_file("cannot read ", path, reason);
        return NULL;
    }
    aion_rt_string_release(path);
    return text;
}

/* What the elements of a list of strings need, like the code the compiler emits. */
static void retain_element(const char *slot) {
    aion_rt_string_retain(*(AionString *const *)slot);
}

static void release_element(const char *slot) {
    aion_rt_string_release(*(AionString *const *)slot);
}

static AionString *quote_element(const char *slot) {
    retain_element(slot);
    return aion_rt_string_quote(*(AionString *const *)slot);
}

static const AionElement STRING_ELEMENT = {sizeof(AionString *), retain_element, release_element,
                                           quote_element};

/* Adds a new string with these bytes to a list. */
static AionList *add_text(AionList *list, const char *start, const char *end) {
    list = aion_rt_list_reserve(list, &STRING_ELEMENT, 1);
    AionString **slot = (AionString **)element_at(list, list->length);
    *slot = new_string(start, end - start, end - start);
    list->length++;
    return list;
}

AionList *aion_rt_io_read_lines(AionString *path) {
    AionString *text = aion_rt_io_read_file(path);
    if (text == NULL) {
        return NULL;
    }
    AionList *lines = &aion_rt_empty_list;
    const char *at = text->bytes;
    const char *end = at + text->length;
    while (at < end) {
        const char *stop = memchr(at, '\n', (size_t)(end - at));
        const char *next = stop == NULL ? end : stop + 1;
        stop = stop == NULL ? end : stop;
        if (stop != end && stop > at && stop[-1] == '\r') {
            stop--;
        }
        lines = add_text(lines, at, stop);
        at = next;
    }
    aion_rt_string_release(text);
    return lines;
}

static void write_to(AionString *path, AionString *text, const char *mode) {
    const char *reason = NULL;
    FILE *file = open_file(path, mode, &reason);
    if (file != NULL) {
        size_t length = (size_t)text->length;
        if (fwrite(text->bytes, 1, length, file) != length) {
            reason = strerror(errno);
        }
        /* A full disk may be noticed only here. */
        if (fclose(file) != 0 && reason == NULL) {
            reason = strerror(errno);
        }
    }
    aion_rt_string_release(text);
    if (reason != NULL) {
        fail_with_file("cannot write ", path, reason);
        return;
    }
    aion_rt_string_release(path);
}

void aion_rt_io_write_file(AionString *path, AionString *text) {
    write_to(path, text, "wb");
}

void aion_rt_io_append_file(AionString *path, AionString *text) {
    write_to(path, text, "ab");
}

/* The functions of `std.string`, declared in std/string.aion. Text is always valid
 * UTF-8, so a search for whole characters can compare bytes. */

static int starts_character(char byte) {
    return ((unsigned char)byte & 0xc0) != 0x80;
}

static int64_t count_characters(const char *at, const char *end) {
    int64_t count = 0;
    for (; at < end; at++) {
        count += starts_character(*at);
    }
    return count;
}

/* The first `part` between two addresses, or NULL. */
static const char *find_part(const char *at, const char *end, const AionString *part) {
    if (part->length == 0) {
        return at;
    }
    while (end - at >= part->length) {
        size_t starts = (size_t)(end - at - part->length + 1);
        at = memchr(at, part->bytes[0], starts);
        if (at == NULL) {
            return NULL;
        }
        if (memcmp(at, part->bytes, (size_t)part->length) == 0) {
            return at;
        }
        at++;
    }
    return NULL;
}

int64_t aion_rt_string_length(AionString *text) {
    int64_t count = count_characters(text->bytes, text->bytes + text->length);
    aion_rt_string_release(text);
    return count;
}

int64_t aion_rt_string_find(AionString *text, AionString *part) {
    const char *found = find_part(text->bytes, text->bytes + text->length, part);
    int64_t position = found == NULL ? -1 : count_characters(text->bytes, found);
    aion_rt_string_release(text);
    aion_rt_string_release(part);
    return position;
}

_Bool aion_rt_string_contains(AionString *text, AionString *part) {
    return aion_rt_string_find(text, part) >= 0;
}

/* Whether `part` is in a text at an offset. Takes over both. */
static _Bool has_at(AionString *text, AionString *part, int64_t offset) {
    _Bool has = offset >= 0 && part->length <= text->length &&
                memcmp(text->bytes + offset, part->bytes, (size_t)part->length) == 0;
    aion_rt_string_release(text);
    aion_rt_string_release(part);
    return has;
}

_Bool aion_rt_string_starts_with(AionString *text, AionString *part) {
    return has_at(text, part, 0);
}

_Bool aion_rt_string_ends_with(AionString *text, AionString *part) {
    return has_at(text, part, text->length - part->length);
}

/* A new string with a part of a text, which it takes over. */
static AionString *part_of(AionString *text, const char *start, const char *end) {
    AionString *part = new_string(start, end - start, end - start);
    aion_rt_string_release(text);
    return part;
}

AionString *aion_rt_string_slice(AionString *text, int64_t start, int64_t end) {
    const char *stop = text->bytes + text->length;
    const char *first = stop;
    const char *last = stop;
    int64_t position = 0;
    for (const char *at = text->bytes; at < stop; at++) {
        if (!starts_character(*at)) {
            continue;
        }
        if (first == stop && position >= start) {
            first = at;
        }
        if (position >= end) {
            last = at;
            break;
        }
        position++;
    }
    return part_of(text, first < last ? first : last, last);
}

AionList *aion_rt_string_split(AionString *text, AionString *separator) {
    AionList *parts = &aion_rt_empty_list;
    const char *at = text->bytes;
    const char *end = at + text->length;
    if (separator->length == 0) {
        while (at < end) {
            const char *next = at + 1;
            while (next < end && !starts_character(*next)) {
                next++;
            }
            parts = add_text(parts, at, next);
            at = next;
        }
    } else {
        const char *found;
        while ((found = find_part(at, end, separator)) != NULL) {
            parts = add_text(parts, at, found);
            at = found + separator->length;
        }
        parts = add_text(parts, at, end);
    }
    aion_rt_string_release(text);
    aion_rt_string_release(separator);
    return parts;
}

/* An empty string with room for `count` pieces of `size` bytes and `extra` more. */
static AionString *string_with_room(int64_t count, int64_t size, int64_t extra) {
    if (size > 0 && count > (MAX_STRING_LENGTH - extra) / size) {
        static const char message[] = "string is too long";
        aion_rt_panic(message, sizeof message - 1);
    }
    return new_string("", 0, count * size + extra);
}

/* Adds bytes to a string that has room for them. */
static void add_bytes(AionString *string, const char *bytes, int64_t length) {
    memcpy(string->bytes + string->length, bytes, (size_t)length);
    string->length += length;
}

AionString *aion_rt_string_join(AionList *parts, AionString *separator) {
    int64_t length = 0;
    for (int64_t i = 0; i < parts->length; i++) {
        AionString *part = *(AionString **)element_at(parts, i);
        if (part->length > MAX_STRING_LENGTH - length) {
            static const char message[] = "string is too long";
            aion_rt_panic(message, sizeof message - 1);
        }
        length += part->length;
    }
    AionString *text = string_with_room(parts->length, separator->length, length);
    for (int64_t i = 0; i < parts->length; i++) {
        AionString *part = *(AionString **)element_at(parts, i);
        if (i > 0) {
            add_bytes(text, separator->bytes, separator->length);
        }
        add_bytes(text, part->bytes, part->length);
    }
    aion_rt_list_release(parts);
    aion_rt_string_release(separator);
    return text;
}

AionString *aion_rt_string_replace(AionString *text, AionString *old, AionString *new) {
    const char *at = text->bytes;
    const char *end = at + text->length;
    int64_t count = 0;
    /* Nothing is in the text zero times, and "" would be everywhere. */
    if (old->length > 0) {
        while ((at = find_part(at, end, old)) != NULL) {
            count++;
            at += old->length;
        }
    }
    AionString *result = text;
    if (count > 0) {
        result = string_with_room(count, new->length, text->length - count * old->length);
        at = text->bytes;
        const char *found;
        while ((found = find_part(at, end, old)) != NULL) {
            add_bytes(result, at, found - at);
            add_bytes(result, new->bytes, new->length);
            at = found + old->length;
        }
        add_bytes(result, at, end - at);
        aion_rt_string_release(text);
    }
    aion_rt_string_release(old);
    aion_rt_string_release(new);
    return result;
}

AionString *aion_rt_string_trim(AionString *text) {
    const char *start = text->bytes;
    const char *end = start + text->length;
    trim(&start, &end);
    return part_of(text, start, end);
}

/* The other case of Latin letters, also with accents, Greek and Cyrillic ones up to
 * U+052F, or the same character. All results take as many bytes. Letters whose other
 * case is longer or depends on the language stay as they are. */

static unsigned lower_of(unsigned c) {
    if ((c >= 'A' && c <= 'Z') || (c >= 0xc0 && c <= 0xde && c != 0xd7) ||
        (c >= 0x391 && c <= 0x3ab && c != 0x3a2) || (c >= 0x410 && c <= 0x42f)) {
        return c + 32;
    }
    int is_even = c % 2 == 0;
    if ((is_even && ((c >= 0x100 && c <= 0x136 && c != 0x130) || (c >= 0x14a && c <= 0x176) ||
                     (c >= 0x48a && c <= 0x4be) || (c >= 0x4d0 && c <= 0x52e))) ||
        (!is_even && ((c >= 0x139 && c <= 0x147) || (c >= 0x179 && c <= 0x17d)))) {
        return c + 1;
    }
    if (c >= 0x400 && c <= 0x40f) {
        return c + 80;
    }
    if (c >= 0x388 && c <= 0x38a) {
        return c + 37;
    }
    switch (c) {
    case 0x178: return 0xff;
    case 0x386: return 0x3ac;
    case 0x38c: return 0x3cc;
    case 0x38e: case 0x38f: return c + 63;
    default: return c;
    }
}

static unsigned upper_of(unsigned c) {
    if ((c >= 'a' && c <= 'z') || (c >= 0xe0 && c <= 0xfe && c != 0xf7) ||
        (c >= 0x3b1 && c <= 0x3cb && c != 0x3c2) || (c >= 0x430 && c <= 0x44f)) {
        return c - 32;
    }
    int is_even = c % 2 == 0;
    if ((!is_even && ((c >= 0x101 && c <= 0x137 && c != 0x131) || (c >= 0x14b && c <= 0x177) ||
                      (c >= 0x48b && c <= 0x4bf) || (c >= 0x4d1 && c <= 0x52f))) ||
        (is_even && ((c >= 0x13a && c <= 0x148) || (c >= 0x17a && c <= 0x17e)))) {
        return c - 1;
    }
    if (c >= 0x450 && c <= 0x45f) {
        return c - 80;
    }
    if (c >= 0x3ad && c <= 0x3af) {
        return c - 37;
    }
    switch (c) {
    case 0xff: return 0x178;
    case 0x3ac: return 0x386;
    case 0x3c2: return 0x3a3;
    case 0x3cc: return 0x38c;
    case 0x3cd: case 0x3ce: return c - 63;
    default: return c;
    }
}

static AionString *map_letters(AionString *text, unsigned (*map)(unsigned)) {
    AionString *result = part_of(text, text->bytes, text->bytes + text->length);
    for (int64_t i = 0; i < result->length; i++) {
        unsigned char first = (unsigned char)result->bytes[i];
        if (first < 0x80) {
            result->bytes[i] = (char)map(first);
        } else if (first >= 0xc0 && first < 0xe0) {
            unsigned second = (unsigned char)result->bytes[i + 1];
            unsigned mapped = map((first & 0x1fu) << 6 | (second & 0x3fu));
            result->bytes[i] = (char)(0xc0 | mapped >> 6);
            result->bytes[++i] = (char)(0x80 | (mapped & 0x3f));
        }
    }
    return result;
}

AionString *aion_rt_string_upper(AionString *text) {
    return map_letters(text, upper_of);
}

AionString *aion_rt_string_lower(AionString *text) {
    return map_letters(text, lower_of);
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
