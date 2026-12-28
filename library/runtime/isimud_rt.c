/* The Isimud v0.1 runtime for hosted targets. The driver embeds this file and
 * compiles it into every executable. Its functions are declared in
 * crates/isimud-codegen/src/llvm.rs; keep the two in step. */

/* Before LLVM 18, `i128` was placed at multiples of 8 bytes on x86-64, and C places it at multiples
 * of 16, so both would look for the parts of a struct in different places. The versions of Apple
 * count in another way, and its processors have the same rule in all. */
#if defined(__x86_64__) && !defined(__apple_build_version__) && __clang_major__ < 18
#error "Isimud needs clang 18 or newer"
#endif

#ifdef _WIN32
/* The names of the C standard are not outdated. */
#define _CRT_SECURE_NO_WARNINGS
#elif defined(__linux__) && !defined(_GNU_SOURCE)
/* Older versions of glibc only declare `posix_spawn_file_actions_addchdir_np` with it. */
#define _GNU_SOURCE
#endif

#include <errno.h>
#include <inttypes.h>
#include <locale.h>
#include <stddef.h>
#include <math.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <time.h>

#ifdef _WIN32
#define WIN32_LEAN_AND_MEAN
/* `GetCurrentThreadStackLimits` needs Windows 8. */
#ifndef _WIN32_WINNT
#define _WIN32_WINNT 0x0602
#endif
#include <corecrt_startup.h>
#include <fcntl.h>
#include <direct.h>
#include <io.h>
#include <sys/stat.h>
#include <winsock2.h>
#include <ws2tcpip.h>
#include <windows.h>
/* After it, as they need its types. */
#include <bcrypt.h>
#include <wincrypt.h>
#define SECURITY_WIN32
#include <security.h>
#include <winternl.h>
/* The structs that know TLS 1.3. */
#define SCHANNEL_USE_BLACKLISTS
#include <schannel.h>
#include <winioctl.h>
#pragma comment(lib, "advapi32")
#pragma comment(lib, "crypt32")
#pragma comment(lib, "secur32")
#pragma comment(lib, "bcrypt")
#pragma comment(lib, "ws2_32")
#else
#include <arpa/inet.h>
#include <dirent.h>
#include <dlfcn.h>
#include <fcntl.h>
#include <netdb.h>
#include <netinet/in.h>
#include <netinet/tcp.h>
#include <poll.h>
#include <pwd.h>
#include <signal.h>
#include <spawn.h>
#include <sys/resource.h>
#include <sys/socket.h>
#include <sys/stat.h>
#include <sys/utsname.h>
#include <sys/wait.h>
#ifdef __APPLE__
#include <Security/SecureTransport.h>
#include <Security/Security.h>
#include <mach/mach.h>
#include <sys/random.h>
#include <sys/sysctl.h>
#else
#include <sched.h>
#endif
#include <unistd.h>
#endif

/* The driver sets this for programs that use threads. Then each thread has its own of what
 * is below, and so counts references without waiting for others. */
#ifdef ISIMUD_RT_THREADS
#ifdef _WIN32
#include <process.h>
#else
#include <pthread.h>
#endif
#define PER_THREAD _Thread_local
#else
#define PER_THREAD
#endif

#ifdef _WIN32
/* The code page of the console before the program, or 0 if it was not changed. */
static UINT old_code_page = 0;

/* A console reads what it gets in the code page of the system, but text here is UTF-8. */
static void use_utf8_console(void) {
    DWORD mode;
    if (GetConsoleMode(GetStdHandle(STD_OUTPUT_HANDLE), &mode) ||
        GetConsoleMode(GetStdHandle(STD_ERROR_HANDLE), &mode)) {
        UINT found = GetConsoleOutputCP();
        if (found != CP_UTF8 && SetConsoleOutputCP(CP_UTF8)) {
            old_code_page = found;
        }
    }
}

/* The console outlives the program, so the next one finds it as it was. */
static void restore_console(void) {
    if (old_code_page != 0) {
        fflush(stdout);
        SetConsoleOutputCP(old_code_page);
        old_code_page = 0;
    }
}
#endif

#ifdef ISIMUD_RT_THREADS
#ifdef _WIN32
typedef SRWLOCK Mutex;
typedef CONDITION_VARIABLE Condition;
#define NEW_MUTEX SRWLOCK_INIT
#define NEW_CONDITION CONDITION_VARIABLE_INIT
#define LOCK(mutex) AcquireSRWLockExclusive(&(mutex))
#define UNLOCK(mutex) ReleaseSRWLockExclusive(&(mutex))
#define TRY_LOCK(mutex) TryAcquireSRWLockExclusive(&(mutex))
#else
typedef pthread_mutex_t Mutex;
typedef pthread_cond_t Condition;
#define NEW_MUTEX PTHREAD_MUTEX_INITIALIZER
#define NEW_CONDITION PTHREAD_COND_INITIALIZER
#define LOCK(mutex) ((void)pthread_mutex_lock(&(mutex)))
#define UNLOCK(mutex) ((void)pthread_mutex_unlock(&(mutex)))
#define TRY_LOCK(mutex) (pthread_mutex_trylock(&(mutex)) == 0)
#endif
/* For the table of open files, and for who reads the input. */
static Mutex files_mutex = NEW_MUTEX;
static Mutex input_mutex = NEW_MUTEX;
#ifndef _WIN32
/* Windows guards its variables itself. */
static Mutex variables_mutex = NEW_MUTEX;
#endif
#else
#define LOCK(mutex) ((void)0)
#define UNLOCK(mutex) ((void)0)
#define TRY_LOCK(mutex) 1
#endif

/* Called after what `println` writes. */
void isimud_rt_end_line(void) {
    putchar('\n');
}

/* Called after what `print` writes. A terminal shows text only once its line ends or
 * the buffer is written out, so that happens here. */
void isimud_rt_show(void) {
    static PER_THREAD int is_terminal = -1;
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

void isimud_rt_print_int(int64_t value) {
    printf("%" PRId64, value);
}

void isimud_rt_print_uint(uint64_t value) {
    printf("%" PRIu64, value);
}

/* Numbers of 128 bits come from the program in two halves, the low one first, and go back
 * through memory. Dividing them, or converting them to and from `double`, would call
 * functions that not every system has, so that is done here. */
typedef unsigned __int128 Wide;

static Wide wide_of(uint64_t low, uint64_t high) {
    return (Wide)high << 64 | low;
}

static Wide distance_from_zero(Wide value, _Bool *is_negative) {
    *is_negative = value >> 127 != 0;
    return *is_negative ? 0 - value : value;
}

static Wide divide_wide(Wide left, Wide right, Wide *rest) {
    if ((left | right) >> 64 == 0) {
        *rest = (uint64_t)left % (uint64_t)right;
        return (uint64_t)left / (uint64_t)right;
    }
    Wide quotient = 0, over = 0;
    for (int bit = 127; bit >= 0; bit--) {
        /* What moves out at the top makes it larger than any divisor. */
        _Bool is_larger = over >> 127 != 0;
        over = over << 1 | (left >> bit & 1);
        if (is_larger || over >= right) {
            over -= right;
            quotient |= (Wide)1 << bit;
        }
    }
    *rest = over;
    return quotient;
}

/* Returns whether the product does not fit. */
static int32_t multiply_wide(Wide *out, Wide left, Wide right) {
    uint64_t left_high = (uint64_t)(left >> 64), right_high = (uint64_t)(right >> 64);
    /* At most one of these is not zero, unless the product does not fit. */
    Wide middle = (Wide)left_high * (uint64_t)right + (Wide)right_high * (uint64_t)left;
    Wide low = (Wide)(uint64_t)left * (uint64_t)right;
    *out = low + (middle << 64);
    return (left_high != 0 && right_high != 0) || middle >> 64 != 0 || *out < low;
}

int32_t isimud_rt_umul(Wide *out, uint64_t a, uint64_t b, uint64_t c, uint64_t d) {
    return multiply_wide(out, wide_of(a, b), wide_of(c, d));
}

int32_t isimud_rt_smul(Wide *out, uint64_t a, uint64_t b, uint64_t c, uint64_t d) {
    _Bool left_negative, right_negative;
    Wide left = distance_from_zero(wide_of(a, b), &left_negative);
    Wide right = distance_from_zero(wide_of(c, d), &right_negative);
    int32_t is_over = multiply_wide(out, left, right);
    _Bool is_negative = left_negative != right_negative;
    is_over |= *out > ((Wide)1 << 127) - !is_negative;
    if (is_negative) {
        *out = 0 - *out;
    }
    return is_over;
}

int32_t isimud_rt_udiv(Wide *out, uint64_t a, uint64_t b, uint64_t c, uint64_t d) {
    Wide rest;
    *out = divide_wide(wide_of(a, b), wide_of(c, d), &rest);
    return 0;
}

int32_t isimud_rt_urem(Wide *out, uint64_t a, uint64_t b, uint64_t c, uint64_t d) {
    divide_wide(wide_of(a, b), wide_of(c, d), out);
    return 0;
}

int32_t isimud_rt_sdiv(Wide *out, uint64_t a, uint64_t b, uint64_t c, uint64_t d) {
    _Bool left_negative, right_negative;
    Wide left = distance_from_zero(wide_of(a, b), &left_negative), rest;
    Wide quotient = divide_wide(left, distance_from_zero(wide_of(c, d), &right_negative), &rest);
    *out = left_negative != right_negative ? 0 - quotient : quotient;
    return 0;
}

int32_t isimud_rt_srem(Wide *out, uint64_t a, uint64_t b, uint64_t c, uint64_t d) {
    _Bool left_negative, right_negative;
    Wide left = distance_from_zero(wide_of(a, b), &left_negative), rest;
    divide_wide(left, distance_from_zero(wide_of(c, d), &right_negative), &rest);
    *out = left_negative ? 0 - rest : rest;
    return 0;
}

/* The highest 64 bits that matter, and how many were left out. If any of those was one,
 * so is the last bit, which keeps the rounding that follows right. */
static uint64_t shorten(Wide value, int *left_out) {
    *left_out = 0;
    _Bool has_more = 0;
    while (value >> 64 != 0) {
        has_more |= value & 1;
        value >>= 1;
        ++*left_out;
    }
    return (uint64_t)value | has_more;
}

double isimud_rt_double_from_u128(uint64_t low, uint64_t high) {
    int left_out;
    uint64_t start = shorten(wide_of(low, high), &left_out);
    return ldexp((double)start, left_out);
}

double isimud_rt_double_from_i128(uint64_t low, uint64_t high) {
    _Bool is_negative;
    Wide value = distance_from_zero(wide_of(low, high), &is_negative);
    double number = isimud_rt_double_from_u128((uint64_t)value, (uint64_t)(value >> 64));
    return is_negative ? -number : number;
}

float isimud_rt_float_from_u128(uint64_t low, uint64_t high) {
    int left_out;
    uint64_t start = shorten(wide_of(low, high), &left_out);
    return ldexpf((float)start, left_out);
}

float isimud_rt_float_from_i128(uint64_t low, uint64_t high) {
    _Bool is_negative;
    Wide value = distance_from_zero(wide_of(low, high), &is_negative);
    float number = isimud_rt_float_from_u128((uint64_t)value, (uint64_t)(value >> 64));
    return is_negative ? -number : number;
}

/* The program has checked that these whole numbers fit. */
int32_t isimud_rt_u128_from_double(Wide *out, double value) {
    double high = floor(ldexp(value, -64));
    *out = wide_of((uint64_t)(value - ldexp(high, 64)), (uint64_t)high);
    return 0;
}

int32_t isimud_rt_i128_from_double(Wide *out, double value) {
    isimud_rt_u128_from_double(out, fabs(value));
    if (value < 0) {
        *out = 0 - *out;
    }
    return 0;
}

/* Enough for the 39 digits of the largest number and a sign. */
enum { WIDE_TEXT_SIZE = 40 };

/* Writes the digits at the end of the text and returns where they start. */
static int format_wide(Wide value, _Bool is_negative, char *out) {
    int start = WIDE_TEXT_SIZE;
    do {
        Wide digit;
        value = divide_wide(value, 10, &digit);
        out[--start] = (char)('0' + (int)digit);
    } while (value != 0);
    if (is_negative) {
        out[--start] = '-';
    }
    return start;
}

static int format_u128(uint64_t low, uint64_t high, char *out) {
    return format_wide(wide_of(low, high), 0, out);
}

static int format_i128(uint64_t low, uint64_t high, char *out) {
    _Bool is_negative;
    Wide value = distance_from_zero(wide_of(low, high), &is_negative);
    return format_wide(value, is_negative, out);
}

void isimud_rt_print_u128(uint64_t low, uint64_t high) {
    char text[WIDE_TEXT_SIZE];
    int start = format_u128(low, high, text);
    fwrite(text + start, 1, (size_t)(WIDE_TEXT_SIZE - start), stdout);
}

void isimud_rt_print_i128(uint64_t low, uint64_t high) {
    char text[WIDE_TEXT_SIZE];
    int start = format_i128(low, high, text);
    fwrite(text + start, 1, (size_t)(WIDE_TEXT_SIZE - start), stdout);
}

/* Enough for any `float`: a sign, 17 digits, a point and "e-324", or up to four
 * zeros after "0." instead of the exponent. */
enum { FLOAT_TEXT_SIZE = 32 };

/* Writes the shortest decimal that reads back as the same value, as `f32` if it is one,
 * without a NUL. Returns its length. */
static int format_float(double value, _Bool is_f32, char *out) {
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
    } while ((is_f32 ? strtof(text, NULL) : strtod(text, NULL)) != value && ++precision < 17);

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

void isimud_rt_print_float(double value) {
    char text[FLOAT_TEXT_SIZE];
    fwrite(text, 1, (size_t)format_float(value, 0, text), stdout);
}

void isimud_rt_print_f32(float value) {
    char text[FLOAT_TEXT_SIZE];
    fwrite(text, 1, (size_t)format_float(value, 1, text), stdout);
}

void isimud_rt_print_bool(int32_t value) {
    fputs(value ? "true" : "false", stdout);
}

/* Writes a character in UTF-8, in up to 4 bytes. Returns how many. */
static int encode(uint32_t code, char *bytes) {
    if (code < 0x80) {
        bytes[0] = (char)code;
        return 1;
    }
    int more = code < 0x800 ? 1 : code < 0x10000 ? 2 : 3;
    int length = 0;
    bytes[length++] = (char)((0xFF00 >> (more + 1) & 0xFF) | code >> 6 * more);
    while (more-- > 0) {
        bytes[length++] = (char)(0x80 | (code >> 6 * more & 0x3F));
    }
    return length;
}

/* The character that begins at `at`. Goes on to the next one. */
static uint32_t decode(const char **at, const char *end) {
    unsigned char first = (unsigned char)*(*at)++;
    int more = first < 0x80 ? 0 : first < 0xE0 ? 1 : first < 0xF0 ? 2 : 3;
    uint32_t code = more == 0 ? first : first & (0x3FU >> more);
    while (more-- > 0 && *at < end) {
        code = code << 6 | (*(*at)++ & 0x3F);
    }
    return code;
}

void isimud_rt_print_char(uint32_t value) {
    char bytes[4];
    fwrite(bytes, 1, (size_t)encode(value, bytes), stdout);
}

/* The remainder that goes with rounding down, with the sign of `right`. */
/* Whether a power of integers fits. `exponent` is not negative. */
static _Bool power(int64_t base, int64_t exponent, int64_t *result) {
    int64_t product = 1;
    while (exponent > 0) {
        if ((exponent & 1) != 0 && __builtin_mul_overflow(product, base, &product)) {
            return 0;
        }
        exponent >>= 1;
        if (exponent > 0 && __builtin_mul_overflow(base, base, &base)) {
            return 0;
        }
    }
    *result = product;
    return 1;
}

int64_t isimud_rt_power(int64_t base, int64_t exponent) {
    int64_t result = 0;
    power(base, exponent, &result);
    return result;
}

int32_t isimud_rt_power_fits(int64_t base, int64_t exponent) {
    int64_t result;
    return power(base, exponent, &result);
}

double isimud_rt_float_power(double base, double exponent) {
    return pow(base, exponent);
}

/* The functions of `std.math` that the C library has. */

#define MATH(name) \
    double isimud_rt_math_##name(double x) { return name(x); }

MATH(sqrt)
MATH(exp)
MATH(log2)
MATH(log10)
MATH(sin)
MATH(cos)
MATH(tan)
MATH(asin)
MATH(acos)
MATH(atan)
MATH(sinh)
MATH(cosh)
MATH(tanh)

double isimud_rt_math_cbrt(double x) {
    double root = cbrt(x);
    /* Some C libraries miss the last digit, even of the root of 27. */
    double whole = nearbyint(root);
    return whole * whole * whole == x ? whole : root;
}

double isimud_rt_math_lower(double x) { return floor(x); }

/* Unless C code changed the way of rounding, halves go to the even neighbor. */
double isimud_rt_math_nearest(double x) { return nearbyint(x); }

double isimud_rt_math_pow(double base, double exponent) { return pow(base, exponent); }

double isimud_rt_math_hypot(double x, double y) { return hypot(x, y); }

double isimud_rt_math_atan2(double y, double x) { return atan2(y, x); }

double isimud_rt_math_log(double x, double base) {
    /* The logarithm of the closest number to e is exactly 1. */
    return log(x) / log(base);
}

double isimud_rt_floor_rem(double left, double right) {
    double rest = fmod(left, right);
    if (rest == 0) {
        return copysign(0, right);
    }
    return (rest < 0) != (right < 0) ? rest + right : rest;
}

/* The quotient rounded down. Dividing first could round it up: 1.0 / 0.1 is 10.0,
 * though ten times the `float` 0.1 is slightly more than one. This gives the same
 * results as Python. */
double isimud_rt_floor_div(double left, double right) {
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

/* Keeps other threads from writing until `isimud_rt_unlock_output`, so that what one `print`
 * writes stays together. */
void isimud_rt_lock_output(void) {
#ifdef _WIN32
    _lock_file(stdout);
#else
    flockfile(stdout);
#endif
}

void isimud_rt_unlock_output(void) {
#ifdef _WIN32
    _unlock_file(stdout);
#else
    funlockfile(stdout);
#endif
}

/* Two threads can fail at once. Only the first tells, as the program ends with it. */
static void lock_errors(void) {
#ifdef _WIN32
    _lock_file(stderr);
#else
    flockfile(stderr);
#endif
}

_Noreturn void isimud_rt_panic(const char *message, int64_t length) {
    lock_errors();
    fflush(stdout);
    fputs("panic: ", stderr);
    fwrite(message, 1, (size_t)length, stderr);
    fputc('\n', stderr);
    /* `_Exit` leaves behind what waits in a buffer, which Windows can have for a pipe. */
    fflush(stderr);
#ifdef _WIN32
    restore_console();
#endif
    /* Panics do not unwind and run no cleanup. */
    _Exit(101);
}

/* An immutable string, shared by counted references. The compiler lays out
 * literals the same way, in read-only memory and with a negative count.
 * Counts are not atomic, as each belongs to one thread. */
typedef struct {
    int32_t references;
    /* For how many bytes there is room, in eights. */
    uint32_t room;
    int64_t length;
    /* May contain NUL bytes and does not end with one. */
    char bytes[];
} IsimudString;

/* What `assert` calls if its condition is false. The text can be NULL. */
_Noreturn void isimud_rt_failed_assert(const char *start, int64_t start_length,
                                     const IsimudString *detail, const char *place,
                                     int64_t place_length) {
    int64_t middle = detail == NULL ? 0 : detail->length;
    int64_t length = start_length + middle + place_length;
    char *message = malloc((size_t)length);
    if (message == NULL) {
        isimud_rt_panic(start, start_length);
    }
    memcpy(message, start, (size_t)start_length);
    if (detail != NULL) {
        memcpy(message + start_length, detail->bytes, (size_t)middle);
    }
    memcpy(message + start_length + middle, place, (size_t)place_length);
    isimud_rt_panic(message, length);
}

/* Far below the address space, so that sizes can be added and doubled safely. */
static const int64_t MAX_BYTES = PTRDIFF_MAX / 4;

/* What `room` can tell: 32 GiB. */
static const int64_t MAX_STRING_LENGTH = (int64_t)UINT32_MAX * 8 - 16;

/* Set while the collector looks for objects that lead back to themselves. Releasing a value
 * then only shows what it leads to. */
struct IsimudList;
static PER_THREAD void (*visit)(struct IsimudList *) = NULL;

#ifdef ISIMUD_RT_CHECK_LEAKS
/* How many strings and lists are allocated. Tests check that it ends at zero. */
static int64_t objects_in_use = 0;
#define COUNT_OBJECT(change) ((void)__atomic_fetch_add(&objects_in_use, change, __ATOMIC_RELAXED))
#else
#define COUNT_OBJECT(change) ((void)0)
#endif

static int64_t room_of(const IsimudString *string) {
    return (int64_t)string->room * 8;
}

/* Allocates a string, or resizes one that has a single reference. */
static IsimudString *allocate(IsimudString *string, int64_t capacity) {
    if (capacity > MAX_STRING_LENGTH) {
        static const char message[] = "string is too long";
        isimud_rt_panic(message, sizeof message - 1);
    }
    /* Blocks of memory have 8 bytes more than a multiple of 16 in most C libraries. */
    capacity = (capacity + 7) / 16 * 16 + 8;
    IsimudString *result = realloc(string, sizeof(IsimudString) + (size_t)capacity);
    if (result == NULL) {
        static const char message[] = "out of memory";
        isimud_rt_panic(message, sizeof message - 1);
    }
    result->room = (uint32_t)(capacity / 8);
    return result;
}

static IsimudString *new_string(const char *bytes, int64_t length, int64_t capacity) {
    IsimudString *string = allocate(NULL, capacity);
    string->references = 1;
    string->length = length;
    memcpy(string->bytes, bytes, (size_t)length);
    COUNT_OBJECT(1);
    return string;
}

/* Every function below takes over the references it is given, except `retain`,
 * which adds one, and returns a new reference. */

/* Accepts NULL, which the unused parts of an enum hold. */
void isimud_rt_string_retain(IsimudString *string) {
    if (string != NULL && string->references > 0) {
        /* Past the largest number it gets negative, like that of a literal, and stays. */
        string->references = (int32_t)((uint32_t)string->references + 1);
    }
}

/* Accepts NULL, which variables also hold before their first value. */
void isimud_rt_string_release(IsimudString *string) {
    if (string == NULL || string->references < 0 || visit != NULL) {
        return;
    }
    if (--string->references == 0) {
        COUNT_OBJECT(-1);
        free(string);
    }
}

IsimudString *isimud_rt_string_append(IsimudString *left, IsimudString *right) {
    if (right->length > MAX_STRING_LENGTH - left->length) {
        static const char message[] = "string is too long";
        isimud_rt_panic(message, sizeof message - 1);
    }
    int64_t length = left->length + right->length;

    IsimudString *result;
    if (left->references == 1) {
        /* Nobody else can see `left` change. Doubling keeps repeated appending
         * linear. */
        result = left;
        if (length > room_of(left)) {
            int64_t doubled = room_of(left) * 2;
            doubled = doubled > MAX_STRING_LENGTH ? MAX_STRING_LENGTH : doubled;
            result = allocate(left, length > doubled ? length : doubled);
        }
    } else {
        result = new_string(left->bytes, left->length, length);
        isimud_rt_string_release(left);
    }
    memcpy(result->bytes + result->length, right->bytes, (size_t)right->length);
    result->length = length;
    isimud_rt_string_release(right);
    return result;
}

/* Borrows both, which are NULL in the variants of an enum that have no such string. */
int32_t isimud_rt_string_equals(const IsimudString *left, const IsimudString *right) {
    if (left == NULL || right == NULL) {
        return left == right;
    }
    return left->length == right->length &&
           memcmp(left->bytes, right->bytes, (size_t)left->length) == 0;
}

/* Below zero if the left one comes first. Borrows both. UTF-8 sorts as its characters do. */
int32_t isimud_rt_string_compare(const IsimudString *left, const IsimudString *right) {
    int64_t shorter = left->length < right->length ? left->length : right->length;
    int order = memcmp(left->bytes, right->bytes, (size_t)shorter);
    if (order != 0) {
        return order;
    }
    return (left->length > right->length) - (left->length < right->length);
}

/* The digits of a number, after a minus if there has to be one. */
static IsimudString *string_from_digits(uint64_t value, _Bool is_negative) {
    char text[24];
    char *start = text + sizeof text;
    do {
        *--start = (char)('0' + value % 10);
        value /= 10;
    } while (value > 0);
    if (is_negative) {
        *--start = '-';
    }
    int64_t length = text + sizeof text - start;
    return new_string(start, length, length);
}

IsimudString *isimud_rt_string_from_int(int64_t value) {
    /* The smallest number has no positive one, so it becomes unsigned first. */
    return string_from_digits(value < 0 ? 0 - (uint64_t)value : (uint64_t)value, value < 0);
}

IsimudString *isimud_rt_string_from_uint(uint64_t value) {
    return string_from_digits(value, 0);
}

IsimudString *isimud_rt_string_from_float(double value) {
    char text[FLOAT_TEXT_SIZE];
    int length = format_float(value, 0, text);
    return new_string(text, length, length);
}

IsimudString *isimud_rt_string_from_f32(float value) {
    char text[FLOAT_TEXT_SIZE];
    int length = format_float(value, 1, text);
    return new_string(text, length, length);
}

IsimudString *isimud_rt_string_from_u128(uint64_t low, uint64_t high) {
    char text[WIDE_TEXT_SIZE];
    int start = format_u128(low, high, text), length = WIDE_TEXT_SIZE - start;
    return new_string(text + start, length, length);
}

IsimudString *isimud_rt_string_from_i128(uint64_t low, uint64_t high) {
    char text[WIDE_TEXT_SIZE];
    int start = format_i128(low, high, text), length = WIDE_TEXT_SIZE - start;
    return new_string(text + start, length, length);
}

IsimudString *isimud_rt_string_from_bool(int32_t value) {
    int64_t length = value ? 4 : 5;
    return new_string(value ? "true" : "false", length, length);
}

IsimudString *isimud_rt_string_from_char(uint32_t value) {
    char bytes[4];
    int length = encode(value, bytes);
    return new_string(bytes, length, length);
}

/* A `char` as it is written in a program. */
IsimudString *isimud_rt_string_quote_char(uint32_t value) {
    char text[8] = "'";
    int length = 1;
    const char *escapes = "\nn\rr\tt''\\\\";
    const char *found = value > 0 && value < 0x80 ? escapes : NULL;
    while (found != NULL && *found != '\0' && (uint32_t)*found != value) {
        found += 2;
    }
    if (value == 0 || (found != NULL && *found != '\0')) {
        text[length++] = '\\';
        text[length++] = value == 0 ? '0' : found[1];
    } else {
        length += encode(value, text + length);
    }
    text[length++] = '\'';
    return new_string(text, length, length);
}

/* Comes before what `memory.alloc` gives, and keeps it aligned for any type. */
typedef struct {
    _Alignas(16) size_t size;
} MemoryBlock;

/* Resizes a block, or makes a new one if there is none. What is new is zero. */
void *isimud_rt_memory_resize(void *pointer, int64_t count, int64_t size) {
    MemoryBlock *block = pointer ? (MemoryBlock *)pointer - 1 : NULL;
    size_t old_size = block ? block->size : 0;
    if (size > 0 && count > (PTRDIFF_MAX - (int64_t)sizeof(MemoryBlock)) / size) return NULL;
    size_t new_size = (size_t)count * (size_t)size;
    size_t whole = sizeof(MemoryBlock) + new_size;
    MemoryBlock *result = block ? realloc(block, whole) : calloc(1, whole);
    if (!result) return NULL;
    if (!block) COUNT_OBJECT(1);
    result->size = new_size;
    if (block && new_size > old_size) {
        memset((char *)(result + 1) + old_size, 0, new_size - old_size);
    }
    return result + 1;
}

void *isimud_rt_memory_alloc(int64_t count, int64_t size) {
    return isimud_rt_memory_resize(NULL, count, size);
}

void isimud_rt_memory_free(void *pointer) {
    if (!pointer) return;
    COUNT_OBJECT(-1);
    free((MemoryBlock *)pointer - 1);
}

void isimud_rt_memory_copy(void *to, const void *from, int64_t size) {
    memmove(to, from, (size_t)size);
}

/* `null`, or the address as in `0x7ffe`. */
static int format_pointer(void *pointer, char *text, size_t size) {
    if (!pointer) return snprintf(text, size, "null");
    return snprintf(text, size, "0x%" PRIxPTR, (uintptr_t)pointer);
}

void isimud_rt_print_pointer(void *pointer) {
    char text[24];
    format_pointer(pointer, text, sizeof text);
    fputs(text, stdout);
}

IsimudString *isimud_rt_string_from_pointer(void *pointer) {
    char text[24];
    int length = format_pointer(pointer, text, sizeof text);
    return new_string(text, length, length);
}

void isimud_rt_print_string(IsimudString *string) {
    fwrite(string->bytes, 1, (size_t)string->length, stdout);
    isimud_rt_string_release(string);
}

/* Where the last error was raised. No code runs between that and the end of a
 * program that does not handle it, so it is always the place of that one. */
static PER_THREAD const char *raised_at = NULL;
static PER_THREAD int64_t raised_at_length = 0;

void isimud_rt_raised(const char *place, int64_t length) {
    raised_at = place;
    raised_at_length = length;
}

/* Tells it, for an error that waits while other code runs. */
void isimud_rt_last_raised(const char **place, int64_t *length) {
    *place = raised_at;
    *length = raised_at_length;
}

/* The string as it is written in a program. */
IsimudString *isimud_rt_string_quote(IsimudString *string) {
    int64_t escapes = 0;
    for (int64_t i = 0; i < string->length; i++) {
        escapes += string->bytes[i] != 0 && strchr("\"\\{}\n\r\t", string->bytes[i]) != NULL;
        escapes += string->bytes[i] == 0;
    }
    int64_t length = string->length + escapes + 2;
    IsimudString *result = new_string("\"", 1, length);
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
    isimud_rt_string_release(string);
    return result;
}

/* What the compiler tells about a type of element. The functions take the address
 * of one and are NULL if there is nothing to do or no text. */
typedef struct IsimudOutside IsimudOutside;

typedef struct {
    int64_t size;
    void (*retain)(const char *slot);
    void (*release)(const char *slot);
    IsimudString *(*text)(const char *slot);
    int64_t kind;
    /* Whether two are equal. Only for `KIND_OTHER` and `KIND_TUPLE`. */
    int32_t (*equal)(const char *left, const char *right);
    /* Only for the entries of maps, which hold a key and then a value. `equal` compares
     * their values. The size of the key is 0 if it is a string. */
    int64_t key_size;
    int64_t value_offset;
    /* Whether the left one comes before the right one. Only for `KIND_TUPLE`. */
    int32_t (*before)(const char *left, const char *right);
    /* Whether these are the fields of objects that can lead back to themselves. */
    int64_t is_tracked;
    /* For a map whose keys are tuples: how many parts a key has, and then where each starts and
     * its size, which is 0 for a string. NULL for others. */
    const int64_t *key_parts;
    /* Makes each reference in one belong to nobody else, so that it can go to another thread.
     * Only in programs with threads. */
    void (*move)(char *slot);
    /* How other languages see one. NULL in programs without them. */
    const IsimudOutside *outside;
} IsimudElement;

/* How elements are compared. The compiler knows these numbers. */
enum IsimudKind {
    KIND_OTHER,
    KIND_SIGNED,
    KIND_UNSIGNED,
    KIND_FLOAT,
    KIND_STRING,
    KIND_LIST,
    KIND_MAP,
    KIND_TUPLE,
    KIND_CHAR
};

/* A list, shared by counted references like a string. The compiler knows this
 * layout. The elements follow, aligned to 16 bytes, which is enough for all. */
typedef struct IsimudList {
    int64_t references;
    int64_t length;
    union {
        /* While an `init` makes an object, -1 minus how many classes have finished their
         * part of it. */
        int64_t capacity;
        /* Once released: the next one to free. */
        struct IsimudList *next;
    } u;
    const IsimudElement *element;
} IsimudList;

_Static_assert(sizeof(IsimudList) % 16 == 0, "elements must be aligned");

/* All lists without elements begin as this one, which never changes. */
IsimudList isimud_rt_empty_list = {-1, 0, {0}, NULL};

/* What is before each list whose elements are tracked: its neighbors in the ring of all such
 * objects, or NULL while it is not in there. */
typedef struct IsimudLinks {
    struct IsimudLinks *previous;
    struct IsimudLinks *next;
} IsimudLinks;

_Static_assert(sizeof(IsimudLinks) % 16 == 0, "lists must be aligned");

/* The ring starts with the first object, as the address is not known before. */
static PER_THREAD IsimudLinks tracked = {NULL, NULL};
static PER_THREAD int64_t tracked_count = 0;

static void untrack(IsimudList *list) {
    IsimudLinks *links = (IsimudLinks *)list - 1;
    if (links->next != NULL) {
        links->previous->next = links->next;
        links->next->previous = links->previous;
        links->next = links->previous = NULL;
        tracked_count--;
    }
}

/* The memory of freed objects waits here for the next ones, which is faster than to give it back
 * and ask again. There is a chain for each size, in steps of 16 bytes. A sanitizer would not
 * notice that a program uses a freed object, so then all goes back at once. */
#if defined(__has_feature)
#if __has_feature(address_sanitizer)
#define KEEPS_SPARES 0
#endif
#endif
#ifndef KEEPS_SPARES
#define KEEPS_SPARES 1
#endif
enum { SPARE_SIZES = 16, MOST_SPARE_BYTES = 4 << 20 };
typedef struct Spare {
    struct Spare *next;
} Spare;
static PER_THREAD Spare *spares[SPARE_SIZES];
static PER_THREAD int64_t spare_bytes = 0;

/* How many bytes an object takes, with what is before and after its header. */
static int64_t object_size(const IsimudElement *element) {
    int64_t size = (int64_t)(sizeof(IsimudLinks) + sizeof(IsimudList)) + element->size;
    return (size + 15) / 16 * 16;
}

static void *take_spare(int64_t size) {
    if (size / 16 >= SPARE_SIZES || spares[size / 16] == NULL) {
        return NULL;
    }
    Spare *spare = spares[size / 16];
    spares[size / 16] = spare->next;
    spare_bytes -= size;
    return spare;
}

static void give_back(void *block, int64_t size) {
    if (!KEEPS_SPARES || size / 16 >= SPARE_SIZES || spare_bytes + size > MOST_SPARE_BYTES) {
        free(block);
        return;
    }
    Spare *spare = block;
    spare->next = spares[size / 16];
    spares[size / 16] = spare;
    spare_bytes += size;
}

static void free_list(IsimudList *list) {
    COUNT_OBJECT(-1);
    if (list->element->is_tracked) {
        give_back((IsimudLinks *)list - 1, object_size(list->element));
    } else {
        free(list);
    }
}

static char *element_at(const IsimudList *list, int64_t index) {
    return (char *)(list + 1) + index * list->element->size;
}

/* Every function below takes over the references it is given, like those for
 * strings. */

void isimud_rt_list_retain(IsimudList *list) {
    if (list != NULL && list->references > 0) {
        list->references++;
    }
}

/* Lists can be nested without limit, so the ones inside wait here instead of
 * being freed by recursion. */
static PER_THREAD IsimudList *waiting = NULL;
static PER_THREAD int is_freeing = 0;

void isimud_rt_unhandled(IsimudList *error);

/* Accepts NULL, like for strings. */
void isimud_rt_list_release(IsimudList *list) {
    if (list == NULL || list->references < 0) {
        return;
    }
    if (visit != NULL) {
        visit(list);
        return;
    }
    if (--list->references > 0) {
        return;
    }
    if (list->element->is_tracked) {
        untrack(list);
    }
    if (list->u.capacity < 0) {
        list->references = list->u.capacity;
    }
    list->u.next = waiting;
    waiting = list;
    if (is_freeing) {
        return;
    }
    is_freeing = 1;
    while (waiting != NULL) {
        IsimudList *current = waiting;
        waiting = current->u.next;
        if (current->element->release != NULL) {
            for (int64_t i = 0; i < current->length; i++) {
                current->element->release(element_at(current, i));
            }
        }
        free_list(current);
    }
    is_freeing = 0;
}

/* The object whose fields the collector releases, whose `drop` has run already. */
static PER_THREAD IsimudList *cleared = NULL;

/* Whether the collector only wants `drop` to run, and whether it did. */
static PER_THREAD _Bool runs_drops = 0;
static PER_THREAD _Bool has_dropped = 0;

static _Noreturn void kept_by_drop(void) {
    static const char message[] = "an object was kept by its own `drop`";
    isimud_rt_panic(message, sizeof message - 1);
}

/* Runs the `drop` of the object at `slot`, which is about to be freed. It is `drop`, or
 * `failing` if it can give an error. Both release the object. `bases` is how many classes the
 * one that has it extends, which tells whether its part of the object was ever finished. */
void isimud_rt_drop(const char *slot, int64_t bases, void (*drop)(IsimudList *),
                  IsimudList *(*failing)(IsimudList *)) {
    static PER_THREAD int depth = 0;
    IsimudList *object = (IsimudList *)slot - 1;
    if (object == cleared || (visit != NULL && !runs_drops)) {
        return;
    }
    int64_t unfinished = object->references;
    /* The collector finds it with its references, and this still where `init` left it. */
    int64_t made = visit == NULL ? unfinished : object->u.capacity;
    if (made < 0 && bases >= -1 - made) {
        return;
    }
    void (*visitor)(IsimudList *) = visit;
    visit = NULL;
    IsimudList *others = waiting;
    const char *place = raised_at;
    int64_t place_length = raised_at_length;
    /* What it releases is freed at once, unless that led to too many of these calls. */
    int is_deep = depth >= 100;
    int was_freeing = is_freeing;
    if (!is_deep) {
        waiting = NULL;
        is_freeing = 0;
    }
    depth++;
    /* Others can still lead to an object that the collector found, and change that. */
    object->references = visitor == NULL ? 2 : unfinished + 1;
    if (failing != NULL) {
        isimud_rt_unhandled(failing(object));
    } else {
        drop(object);
    }
    has_dropped |= visitor != NULL;
    if (visitor == NULL) {
        if (object->references != 1) {
            kept_by_drop();
        }
        object->references = unfinished;
    }
    visit = visitor;
    depth--;
    if (!is_deep) {
        waiting = others;
        is_freeing = was_freeing;
    }
    raised_at = place;
    raised_at_length = place_length;
}

/* Allocates a list, or resizes one that has a single reference. */
static IsimudList *allocate_list(IsimudList *list, const IsimudElement *element, int64_t capacity) {
    if (capacity > MAX_BYTES / element->size) {
        static const char message[] = "list is too long";
        isimud_rt_panic(message, sizeof message - 1);
    }
    /* Only objects are tracked. They are lists of one element, which never grow. */
    size_t before = element->is_tracked ? sizeof(IsimudLinks) : 0;
    char *block;
    if (element->is_tracked) {
        block = take_spare(object_size(element));
        block = block != NULL ? block : malloc((size_t)object_size(element));
    } else {
        block = realloc(list, sizeof(IsimudList) + (size_t)(capacity * element->size));
    }
    if (block == NULL) {
        static const char message[] = "out of memory";
        isimud_rt_panic(message, sizeof message - 1);
    }
    memset(block, 0, before);
    IsimudList *result = (IsimudList *)(block + before);
    result->u.capacity = capacity;
    return result;
}

/* The collector of objects that lead back to themselves. Counting references never frees
 * them, as each keeps the next. It counts how many references the tracked objects and what
 * they lead to have from each other. What has more than those is still in use, and so is all
 * it leads to. The rest is freed. */

typedef struct {
    IsimudList *list;
    /* How many references it has from the others here. */
    int64_t inner;
    _Bool is_used;
} Node;

static PER_THREAD Node *nodes = NULL;
static PER_THREAD int64_t node_count = 0;
static PER_THREAD int64_t node_room = 0;
/* A table with the places in `nodes`, plus one, of those that are not tracked. While the
 * collector looks at a tracked object, its link to the previous one holds its place instead,
 * as an odd number. */
static PER_THREAD int64_t *places = NULL;
static PER_THREAD int64_t place_count = 0;
static PER_THREAD int64_t place_room = 0;
/* Those that are in use and whose parts have not been looked at. */
static PER_THREAD int64_t *open_nodes = NULL;
static PER_THREAD int64_t open_length = 0;

static PER_THREAD _Bool is_collecting = 0;

/* How many tracked objects there are before the collector runs. */
enum { FIRST_COLLECTION = 10000 };
static PER_THREAD int64_t next_collection = FIRST_COLLECTION;

/* Where the place of a list is in the table, or would be. */
static int64_t *find_place(const IsimudList *list) {
    uint64_t mask = (uint64_t)place_room - 1;
    uint64_t at = ((uint64_t)(uintptr_t)list >> 4) * UINT64_C(0x9E3779B97F4A7C15);
    at ^= at >> 32;
    while (places[at & mask] != 0 && nodes[places[at & mask] - 1].list != list) {
        at++;
    }
    return &places[at & mask];
}

static void *needs(void *memory) {
    if (memory == NULL) {
        static const char message[] = "out of memory";
        isimud_rt_panic(message, sizeof message - 1);
    }
    return memory;
}

static void grow_places(void) {
    int64_t *old = places;
    int64_t old_room = place_room;
    place_room = old_room == 0 ? 1024 : old_room * 2;
    places = needs(calloc((size_t)place_room, sizeof *places));
    for (int64_t i = 0; i < old_room; i++) {
        if (old[i] != 0) {
            *find_place(nodes[old[i] - 1].list) = old[i];
        }
    }
    free(old);
}

static Node *node_of(IsimudList *list) {
    IsimudLinks *links = list->element != NULL && list->element->is_tracked
        ? (IsimudLinks *)list - 1 : NULL;
    int64_t *place = NULL;
    if (links != NULL && links->next != NULL) {
        uintptr_t previous = (uintptr_t)links->previous;
        if (previous & 1) {
            return &nodes[previous >> 1];
        }
    } else {
        if (place_count * 2 >= place_room) {
            grow_places();
        }
        place = find_place(list);
        if (*place != 0) {
            return &nodes[*place - 1];
        }
    }
    if (node_count == node_room) {
        node_room = node_room == 0 ? 1024 : node_room * 2;
        nodes = needs(realloc(nodes, (size_t)node_room * sizeof *nodes));
    }
    nodes[node_count] = (Node){list, 0, 0};
    if (place == NULL) {
        links->previous = (IsimudLinks *)((uintptr_t)node_count << 1 | 1);
    } else {
        *place = node_count + 1;
        place_count++;
    }
    return &nodes[node_count++];
}

static void count_inner(IsimudList *list) {
    node_of(list)->inner++;
}

static void mark_used(IsimudList *list) {
    Node *node = node_of(list);
    if (!node->is_used) {
        node->is_used = 1;
        open_nodes[open_length++] = node - nodes;
    }
}

static void ignore(IsimudList *list) {
    (void)list;
}

/* Calls `visit` for each list that this one leads to. */
static void visit_parts(IsimudList *list) {
    const IsimudElement *element = list->element;
    if (element == NULL || element->release == NULL || element->kind == KIND_STRING) {
        return;
    }
    for (int64_t i = 0; i < list->length; i++) {
        element->release(element_at(list, i));
    }
}

/* Finds out which of the first `count` nodes and of what they lead to are in use. Each of the
 * first has `extra` references that do not count. */
static void find_used(int64_t count, int64_t extra) {
    visit = count_inner;
    for (int64_t i = 0; i < node_count; i++) {
        visit_parts(nodes[i].list);
    }
    open_nodes = needs(malloc((size_t)(node_count + 1) * sizeof *open_nodes));
    open_length = 0;
    for (int64_t i = 0; i < node_count; i++) {
        int64_t outside = nodes[i].list->references - (i < count ? extra : 0);
        if (outside > nodes[i].inner) {
            mark_used(nodes[i].list);
        }
    }
    visit = mark_used;
    while (open_length > 0) {
        visit_parts(nodes[open_nodes[--open_length]].list);
    }
    visit = NULL;
    free(open_nodes);
    open_nodes = NULL;
}

/* Puts the links back too. */
static void forget_nodes(void) {
    IsimudLinks *previous = &tracked;
    for (IsimudLinks *links = tracked.next; links != &tracked; links = links->next) {
        links->previous = previous;
        previous = links;
    }
    tracked.previous = previous;
    free(nodes);
    free(places);
    nodes = NULL;
    places = NULL;
    node_count = node_room = place_count = place_room = 0;
}

/* Frees the objects that only lead to each other. Returns whether there were any. */
static _Bool collect(void) {
    if (is_collecting || tracked_count == 0) {
        return 0;
    }
    is_collecting = 1;
    has_dropped = 0;
    for (IsimudLinks *links = tracked.next; links != &tracked; links = links->next) {
        node_of((IsimudList *)(links + 1));
    }
    int64_t count = node_count;
    find_used(count, 0);
    IsimudList **unused = needs(malloc((size_t)count * sizeof *unused));
    int64_t unused_count = 0;
    for (int64_t i = 0; i < count; i++) {
        if (!nodes[i].is_used) {
            unused[unused_count++] = nodes[i].list;
        }
    }
    forget_nodes();

    /* This keeps them until all are done. */
    for (int64_t i = 0; i < unused_count; i++) {
        unused[i]->references++;
    }
    for (int64_t i = 0; i < unused_count; i++) {
        visit = ignore;
        runs_drops = 1;
        visit_parts(unused[i]);
        runs_drops = 0;
        visit = NULL;
    }
    if (has_dropped) {
        /* A `drop` can have made something lead to one of them. */
        for (int64_t i = 0; i < unused_count; i++) {
            node_of(unused[i]);
        }
        find_used(unused_count, 1);
        for (int64_t i = 0; i < unused_count; i++) {
            if (nodes[i].is_used) {
                kept_by_drop();
            }
        }
        forget_nodes();
    }
    for (int64_t i = 0; i < unused_count; i++) {
        IsimudList *outer = cleared;
        cleared = unused[i];
        visit_parts(unused[i]);
        cleared = outer;
        /* Whatever still leads to it is about to be freed too. */
        unused[i]->length = 0;
    }
    for (int64_t i = 0; i < unused_count; i++) {
        isimud_rt_list_release(unused[i]);
    }
    free(unused);
    /* A multiple of what is left, so that the time for each new object stays the same. Where
     * there is little to find, it looks less often. */
    int64_t left = tracked_count;
    int64_t next = left * (unused_count < left / 4 ? 4 : 2);
    next_collection = next > FIRST_COLLECTION ? next : FIRST_COLLECTION;
    is_collecting = 0;
    return unused_count > 0;
}

static void start_ring(IsimudLinks *ring) {
    if (ring->next == NULL) {
        ring->next = ring->previous = ring;
    }
}

static void add_to_ring(IsimudLinks *ring, IsimudList *list) {
    IsimudLinks *links = (IsimudLinks *)list - 1;
    links->next = ring;
    links->previous = ring->previous;
    ring->previous->next = links;
    ring->previous = links;
}

/* Lets the collector know a new object, which has all its fields. */
void isimud_rt_track(IsimudList *list) {
    start_ring(&tracked);
    if (tracked_count >= next_collection) {
        collect();
    }
    add_to_ring(&tracked, list);
    tracked_count++;
}

/* Each change of a list asks whether it needs a copy, and few do. Inside of a loop, the code for
 * it would only be in the way. */
__attribute__((noinline)) static IsimudList *copy_list(IsimudList *list, const IsimudElement *element,
                                                     int64_t capacity) {
    IsimudList *copy = allocate_list(NULL, element, capacity);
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
    isimud_rt_list_release(list);
    return copy;
}

/* Returns a list with the same elements that nothing else shares. */
IsimudList *isimud_rt_list_own(IsimudList *list) {
    if (list->references == 1 || list->length == 0) {
        return list;
    }
    return copy_list(list, list->element, list->length);
}

/* Like `own`, and with room for `count` more elements. */
IsimudList *isimud_rt_list_reserve(IsimudList *list, const IsimudElement *element, int64_t count) {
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

/* A list with its elements so many times. */
IsimudList *isimud_rt_list_times(IsimudList *list, int64_t count) {
    if (count == 1) {
        return list;
    }
    IsimudList *result = &isimud_rt_empty_list;
    if (count > 1 && list->length > 0) {
        const IsimudElement *element = list->element;
        if (list->length > MAX_BYTES / count) {
            static const char message[] = "list is too long";
            isimud_rt_panic(message, sizeof message - 1);
        }
        result = isimud_rt_list_reserve(result, element, list->length * count);
        result->length = list->length * count;
        int64_t part = list->length * element->size;
        if (part == 1) {
            memset(result + 1, *(char *)(list + 1), (size_t)count);
        } else {
            for (int64_t i = 0; i < count; i++) {
                memcpy((char *)(result + 1) + i * part, list + 1, (size_t)part);
            }
        }
        if (element->retain != NULL) {
            for (int64_t i = 0; i < result->length; i++) {
                element->retain(element_at(result, i));
            }
        }
    }
    isimud_rt_list_release(list);
    return result;
}

/* Takes both lists, so it can grow the left one in place. */
IsimudList *isimud_rt_list_join(IsimudList *left, IsimudList *right) {
    if (left->length == 0) {
        isimud_rt_list_release(left);
        return right;
    }
    if (right->length > 0) {
        const IsimudElement *element = right->element;
        left = isimud_rt_list_reserve(left, element, right->length);
        memcpy(element_at(left, left->length), right + 1,
               (size_t)(right->length * element->size));
        left->length += right->length;
        if (element->retain != NULL) {
            for (int64_t i = 0; i < right->length; i++) {
                element->retain(element_at(right, i));
            }
        }
    }
    isimud_rt_list_release(right);
    return left;
}

/* The functions from here to `isimud_rt_list_find` keep the references of the program.
 * The ones that change a list need one that nothing else shares. */

/* Moves the elements from an index on, to make room for one. The list has room. */
void isimud_rt_list_open(IsimudList *list, int64_t index) {
    char *slot = element_at(list, index);
    int64_t size = list->element->size;
    memmove(slot + size, slot, (size_t)((list->length - index) * size));
    list->length++;
}

/* Closes the gap of an element that was taken out. */
void isimud_rt_list_close(IsimudList *list, int64_t index) {
    char *slot = element_at(list, index);
    int64_t size = list->element->size;
    list->length--;
    memmove(slot, slot + size, (size_t)((list->length - index) * size));
}

int32_t isimud_rt_list_equals(const IsimudList *left, const IsimudList *right);
int32_t isimud_rt_map_equals(const IsimudList *left, const IsimudList *right);

static double float_at(const IsimudElement *element, const char *slot) {
    return element->size == sizeof(float) ? *(const float *)slot : *(const double *)slot;
}

static _Bool same_elements(const IsimudElement *element, const char *left, const char *right) {
    switch (element->kind) {
    case KIND_FLOAT:
        return float_at(element, left) == float_at(element, right);
    case KIND_STRING:
        return isimud_rt_string_equals(*(IsimudString *const *)left, *(IsimudString *const *)right);
    case KIND_LIST:
        /* As deep as the type, which is written in the program. */
        return isimud_rt_list_equals(*(IsimudList *const *)left, *(IsimudList *const *)right);
    case KIND_MAP:
        return isimud_rt_map_equals(*(IsimudList *const *)left, *(IsimudList *const *)right);
    case KIND_OTHER:
    case KIND_TUPLE:
        return element->equal(left, right) != 0;
    default:
        return memcmp(left, right, (size_t)element->size) == 0;
    }
}

/* Borrows both, which are NULL in the variants of an enum that have no such list. */
int32_t isimud_rt_list_equals(const IsimudList *left, const IsimudList *right) {
    if (left == NULL || right == NULL) {
        return left == right;
    }
    if (left->length != right->length) {
        return 0;
    }
    for (int64_t i = 0; i < left->length; i++) {
        if (!same_elements(left->element, element_at(left, i), element_at(right, i))) {
            return 0;
        }
    }
    return 1;
}

/* Whether two values of type `any` are of one type and equal. Borrows both, which are NULL
 * in the variants of an enum that have no such value. */
int32_t isimud_rt_any_equals(const IsimudList *left, const IsimudList *right) {
    if (left == NULL || right == NULL) {
        return left == right;
    }
    return left->element == right->element && isimud_rt_list_equals(left, right);
}

/* Whether an element comes before another one. NaN comes last. */
static _Bool goes_before(const IsimudElement *element, const char *left, const char *right) {
    switch (element->kind) {
    case KIND_TUPLE:
        return element->before(left, right) != 0;
    case KIND_FLOAT: {
        double a = float_at(element, left), b = float_at(element, right);
        return a < b || (b != b && a == a);
    }
    case KIND_STRING: {
        const IsimudString *a = *(IsimudString *const *)left;
        const IsimudString *b = *(IsimudString *const *)right;
        int64_t shorter = a->length < b->length ? a->length : b->length;
        int order = memcmp(a->bytes, b->bytes, (size_t)shorter);
        return order < 0 || (order == 0 && a->length < b->length);
    }
    case KIND_SIGNED:
        switch (element->size) {
        case 1: return *(const int8_t *)left < *(const int8_t *)right;
        case 2: return *(const int16_t *)left < *(const int16_t *)right;
        case 4: return *(const int32_t *)left < *(const int32_t *)right;
        case 8: return *(const int64_t *)left < *(const int64_t *)right;
        default: return *(const __int128 *)left < *(const __int128 *)right;
        }
    default:
        switch (element->size) {
        case 1: return *(const uint8_t *)left < *(const uint8_t *)right;
        case 2: return *(const uint16_t *)left < *(const uint16_t *)right;
        case 4: return *(const uint32_t *)left < *(const uint32_t *)right;
        case 8: return *(const uint64_t *)left < *(const uint64_t *)right;
        default: return *(const Wide *)left < *(const Wide *)right;
        }
    }
}

/* Merges sorted runs, each time twice as long. Equal elements keep their order. */
void isimud_rt_list_sort(IsimudList *list) {
    int64_t count = list->length;
    if (count < 2) {
        return;
    }
    const IsimudElement *element = list->element;
    int64_t size = element->size;
    char *elements = element_at(list, 0);
    char *spare = malloc((size_t)(count * size));
    if (spare == NULL) {
        static const char message[] = "out of memory";
        isimud_rt_panic(message, sizeof message - 1);
    }
    char *from = elements;
    char *to = spare;
    for (int64_t width = 1; width < count; width *= 2) {
        char *out = to;
        for (int64_t start = 0; start < count; start += 2 * width) {
            int64_t middle = start + width < count ? start + width : count;
            int64_t stop = middle + width < count ? middle + width : count;
            const char *left = from + start * size, *left_end = from + middle * size;
            const char *right = left_end, *right_end = from + stop * size;
            /* Runs already in order are only copied. */
            if (right < right_end && goes_before(element, right, left_end - size)) {
                while (left < left_end && right < right_end) {
                    const char **next = goes_before(element, right, left) ? &right : &left;
                    memcpy(out, *next, (size_t)size);
                    *next += size;
                    out += size;
                }
            }
            memcpy(out, left, (size_t)(left_end - left));
            out += left_end - left;
            memcpy(out, right, (size_t)(right_end - right));
            out += right_end - right;
        }
        char *sorted = to;
        to = from;
        from = sorted;
    }
    if (from != elements) {
        memcpy(elements, from, (size_t)(count * size));
    }
    free(spare);
}

void isimud_rt_list_reverse(IsimudList *list) {
    if (list->length < 2) {
        return;
    }
    size_t size = (size_t)list->element->size;
    char *left = element_at(list, 0);
    char *right = element_at(list, list->length - 1);
    for (; left < right; left += size, right -= size) {
        for (size_t i = 0; i < size; i++) {
            char byte = left[i];
            left[i] = right[i];
            right[i] = byte;
        }
    }
}

/* The position of the only element of `wanted`, or -1. */
int64_t isimud_rt_list_find(IsimudList *list, IsimudList *wanted) {
    for (int64_t i = 0; i < list->length; i++) {
        if (same_elements(wanted->element, element_at(list, i), element_at(wanted, 0))) {
            return i;
        }
    }
    return -1;
}

/* The elements from `start` up to `end`, which are inside the list. */
IsimudList *isimud_rt_list_slice(IsimudList *list, int64_t start, int64_t end) {
    if (start == 0 && end == list->length) {
        return list;
    }
    IsimudList *part = &isimud_rt_empty_list;
    if (start < end) {
        const IsimudElement *element = list->element;
        part = allocate_list(NULL, element, end - start);
        COUNT_OBJECT(1);
        part->references = 1;
        part->length = end - start;
        part->element = element;
        memcpy(part + 1, element_at(list, start), (size_t)((end - start) * element->size));
        if (element->retain != NULL) {
            for (int64_t i = 0; i < part->length; i++) {
                element->retain(element_at(part, i));
            }
        }
    }
    isimud_rt_list_release(list);
    return part;
}

/* Maps are lists of entries in the order they were added, followed by a table to find
 * them: for each place, the position of an entry plus one, or 0. An entry goes in the
 * first free place from the one that its key chooses. The capacity is a power of 2, and
 * the table has twice as many places, so that it is never full. The bits of a place that no
 * position needs hold some of the hash of its key, which tells most other keys apart without a
 * look at the entry. The functions for lists that only release or count work for maps too. */

enum { SMALLEST_MAP = 8 };
/* The table has 32 bits for each place, as more of it then fits in the caches. */
static const int64_t LARGEST_MAP = INT64_C(1) << 31;

static uint32_t *table_of(const IsimudList *map) {
    return (uint32_t *)(void *)element_at(map, map->u.capacity);
}

static uint64_t mix(uint64_t bits) {
    bits = (bits ^ bits >> 30) * 0xbf58476d1ce4e5b9u;
    bits = (bits ^ bits >> 27) * 0x94d049bb133111ebu;
    return bits ^ bits >> 31;
}

/* Bits that nobody can guess. */
static void system_random(void *into, size_t size) {
#ifdef _WIN32
    _Bool is_done = BCryptGenRandom(NULL, into, (ULONG)size, BCRYPT_USE_SYSTEM_PREFERRED_RNG) == 0;
#else
    /* It gives at most 256 bytes at once. */
    _Bool is_done = 1;
    for (size_t at = 0; at < size && is_done; at += 256) {
        is_done = getentropy((char *)into + at, size - at < 256 ? size - at : 256) == 0;
    }
#endif
    if (!is_done) {
        static const char message[] = "the system has no random numbers";
        isimud_rt_panic(message, sizeof message - 1);
    }
}

/* A part of every hash, other each time that the program runs. Without it, whoever chooses the
 * keys of a map, as in a server, could choose ones that all go to the same place. The second half
 * comes from the first, and is kept as every hash needs it. */
static uint64_t hash_secrets[2] = {0, 0};

static __attribute__((noinline, cold)) uint64_t choose_secrets(void) {
    uint64_t chosen, found = 0;
    system_random(&chosen, sizeof chosen);
    chosen |= 1;
    /* If another thread was faster, `found` becomes what it chose. */
    if (!__atomic_compare_exchange_n(&hash_secrets[0], &found, chosen, 0, __ATOMIC_RELAXED,
                                     __ATOMIC_RELAXED)) {
        chosen = found;
    }
    /* All threads write the same here. */
    __atomic_store_n(&hash_secrets[1], mix(chosen), __ATOMIC_RELAXED);
    return chosen;
}

/* SipHash-1-3, by Aumasson and Bernstein, which is made for this. */
typedef struct {
    uint64_t a, b, c, d;
} Hash;

static uint64_t rotate(uint64_t bits, int by) {
    return bits << by | bits >> (64 - by);
}

static inline __attribute__((always_inline)) void hash_round(Hash *hash) {
    hash->a += hash->b;
    hash->b = rotate(hash->b, 13) ^ hash->a;
    hash->a = rotate(hash->a, 32);
    hash->c += hash->d;
    hash->d = rotate(hash->d, 16) ^ hash->c;
    hash->a += hash->d;
    hash->d = rotate(hash->d, 21) ^ hash->a;
    hash->c += hash->b;
    hash->b = rotate(hash->b, 17) ^ hash->c;
    hash->c = rotate(hash->c, 32);
}

static inline __attribute__((always_inline)) void hash_word(Hash *hash, uint64_t word) {
    hash->d ^= word;
    hash_round(hash);
    hash->a ^= word;
}

/* The number that up to 7 bytes make, with zeros after them. Bytes in the middle are read twice,
 * which needs no loop and no call. */
static inline __attribute__((always_inline)) uint64_t few_bytes(const char *bytes, int64_t count) {
    if (count >= 4) {
        uint32_t first, final;
        memcpy(&first, bytes, 4);
        memcpy(&final, bytes + count - 4, 4);
        return first | (uint64_t)final << (8 * (count - 4));
    }
    if (count == 0) {
        return 0;
    }
    const unsigned char *parts = (const unsigned char *)bytes;
    return parts[0] | (uint64_t)parts[count / 2] << (8 * (count / 2)) |
           (uint64_t)parts[count - 1] << (8 * (count - 1));
}

static inline __attribute__((always_inline)) void hash_text(Hash *hash, const IsimudString *text) {
    int64_t at = 0;
    for (; at + 8 <= text->length; at += 8) {
        uint64_t part;
        memcpy(&part, text->bytes + at, 8);
        hash_word(hash, part);
    }
    /* The length keeps apart texts that end with zero bytes, and those of a tuple. */
    uint64_t rest = few_bytes(text->bytes + at, text->length - at);
    hash_word(hash, rest | (uint64_t)text->length << 56);
}

static inline __attribute__((always_inline)) _Bool same_texts(const IsimudString *left,
                                                              const IsimudString *right) {
    if (left == right) {
        return 1;
    }
    int64_t length = left->length;
    if (length != right->length) {
        return 0;
    }
    if (length < 8) {
        return few_bytes(left->bytes, length) == few_bytes(right->bytes, length);
    }
    return memcmp(left->bytes, right->bytes, (size_t)length) == 0;
}

/* The size of a string is 0. */
static void hash_part(Hash *hash, const char *key, int64_t size) {
    if (size > 0) {
        uint64_t halves[2] = {0, 0};
        memcpy(halves, key, (size_t)size);
        hash_word(hash, halves[0]);
        if (size > 8) {
            hash_word(hash, halves[1]);
        }
        return;
    }
    hash_text(hash, *(IsimudString *const *)key);
}

static inline __attribute__((always_inline)) Hash start_hash(void) {
    uint64_t secret = __atomic_load_n(&hash_secrets[0], __ATOMIC_RELAXED);
    uint64_t other = __atomic_load_n(&hash_secrets[1], __ATOMIC_RELAXED);
    /* `mix` only gives 0 for 0, so this is only true until both are there. */
    if (__builtin_expect(secret == 0 || other == 0, 0)) {
        secret = choose_secrets();
        other = mix(secret);
    }
    Hash hash = {secret ^ 0x736f6d6570736575u, other ^ 0x646f72616e646f6du,
                 secret ^ 0x6c7967656e657261u, other ^ 0x7465646279746573u};
    return hash;
}

static inline __attribute__((always_inline)) uint64_t end_hash(Hash hash) {
    hash.c ^= 0xff;
    hash_round(&hash);
    hash_round(&hash);
    hash_round(&hash);
    return hash.a ^ hash.b ^ hash.c ^ hash.d;
}

/* Most keys have 8 bytes. Alone, all of their hash stays in registers. */
static inline __attribute__((always_inline)) _Bool has_word_keys(const IsimudElement *element) {
    return element->key_size == 8 && element->key_parts == NULL;
}

static inline __attribute__((always_inline)) uint64_t hash_of_word(uint64_t word) {
    Hash hash = start_hash();
    hash_word(&hash, word);
    return end_hash(hash);
}

static uint64_t hash_of(const IsimudElement *element, const char *key) {
    if (has_word_keys(element)) {
        uint64_t word;
        memcpy(&word, key, 8);
        return hash_of_word(word);
    }
    Hash hash = start_hash();
    const int64_t *parts = element->key_parts;
    if (parts == NULL) {
        hash_part(&hash, key, element->key_size);
    } else {
        for (int64_t i = 0; i < parts[0]; i++) {
            hash_part(&hash, key + parts[1 + 2 * i], parts[2 + 2 * i]);
        }
    }
    return end_hash(hash);
}

static _Bool same_parts(const char *left, const char *right, int64_t size) {
    if (size > 0) {
        return memcmp(left, right, (size_t)size) == 0;
    }
    return same_texts(*(IsimudString *const *)left, *(IsimudString *const *)right);
}

static _Bool same_other_keys(const IsimudElement *element, const char *left, const char *right) {
    const int64_t *parts = element->key_parts;
    if (parts == NULL) {
        return same_parts(left, right, element->key_size);
    }
    for (int64_t i = 0; i < parts[0]; i++) {
        int64_t start = parts[1 + 2 * i];
        if (!same_parts(left + start, right + start, parts[2 + 2 * i])) {
            return 0;
        }
    }
    return 1;
}

static inline __attribute__((always_inline)) _Bool same_keys(const IsimudElement *element,
                                                             const char *left, const char *right) {
    if (has_word_keys(element)) {
        return memcmp(left, right, 8) == 0;
    }
    return same_other_keys(element, left, right);
}

static void release_key(const IsimudElement *element, const char *key) {
    const int64_t *parts = element->key_parts;
    if (parts == NULL && element->key_size == 0) {
        isimud_rt_string_release(*(IsimudString *const *)key);
    }
    for (int64_t i = 0; parts != NULL && i < parts[0]; i++) {
        if (parts[2 + 2 * i] == 0) {
            isimud_rt_string_release(*(IsimudString *const *)(key + parts[1 + 2 * i]));
        }
    }
}

/* The last place of the table, which also has the bits of a position plus one. */
static uint32_t last_place(const IsimudList *map) {
    return (uint32_t)((uint64_t)map->u.capacity * 2 - 1);
}

/* What a place holds for the entry at a position, whose key has this hash. */
static uint32_t place_for(uint64_t hash, int64_t position, uint32_t last) {
    return ((uint32_t)(hash >> 32) & ~last) | (uint32_t)(position + 1);
}

/* The place in the table of a key with this hash, or the free one where it would go. */
static uint32_t place_of(const IsimudList *map, const char *key, uint64_t hash) {
    const uint32_t *table = table_of(map);
    uint32_t last = last_place(map);
    uint32_t place = (uint32_t)hash & last;
    for (; table[place] != 0; place = (place + 1) & last) {
        uint32_t differs = (table[place] ^ (uint32_t)(hash >> 32)) & ~last;
        if (differs == 0 &&
            same_keys(map->element, element_at(map, (table[place] & last) - 1), key)) {
            break;
        }
    }
    return place;
}

/* The position in a place, or -1 if it is free. */
static int64_t position_in(const IsimudList *map, uint32_t place) {
    return (int64_t)(table_of(map)[place] & last_place(map)) - 1;
}

/* Puts all entries in the table, which is empty. No two have the same key. */
static void fill_table(IsimudList *map) {
    enum { GROUP = 32 };
    uint32_t *table = table_of(map);
    uint32_t last = last_place(map);
    uint64_t hashes[GROUP];
    for (int64_t start = 0; start < map->length; start += GROUP) {
        int64_t count = map->length - start < GROUP ? map->length - start : GROUP;
        /* The places are all over the table. Asking for those of a whole group first lets the
         * processor fetch them at the same time. */
        for (int64_t i = 0; i < count; i++) {
            hashes[i] = hash_of(map->element, element_at(map, start + i));
            __builtin_prefetch(&table[(uint32_t)hashes[i] & last], 1);
        }
        for (int64_t i = 0; i < count; i++) {
            uint32_t place = (uint32_t)hashes[i] & last;
            while (table[place] != 0) {
                place = (place + 1) & last;
            }
            table[place] = place_for(hashes[i], start + i, last);
        }
    }
}

/* The position that was found last, in any map. Programs often ask for a key several times in a
 * row, as in `if key in counts: counts[key] += 1`. */
static PER_THREAD int64_t last_found = 0;

/* The same if the entry there has this key, or -1. No other entry of the map has it, so it does
 * not matter which map the position is from, or what happened since. */
static int64_t last_position(const IsimudList *map, const char *key) {
    _Bool is_it = last_found < map->length &&
                  same_keys(map->element, element_at(map, last_found), key);
    return is_it ? last_found : -1;
}

/* The last key of 8 bytes that a map did not have, and its hash. Programs often add it next. */
static PER_THREAD struct {
    uint64_t word, hash;
    _Bool is_known;
} missed;

static inline __attribute__((always_inline)) _Bool has_text_keys(const IsimudElement *element) {
    return element->key_size == 0 && element->key_parts == NULL;
}

static __attribute__((noinline)) int64_t find_text(const IsimudList *map, int64_t size,
                                                   const IsimudString *text) {
    const char *entries = (const char *)(map + 1);
    if (last_found < map->length &&
        same_texts(*(IsimudString *const *)(const void *)(entries + last_found * size), text)) {
        return last_found;
    }
    if (map->length == 0) {
        return -1;
    }
    Hash started = start_hash();
    hash_text(&started, text);
    uint64_t hash = end_hash(started);
    const uint32_t *table = (const void *)(entries + map->u.capacity * size);
    uint32_t last = last_place(map);
    uint32_t place = (uint32_t)hash & last;
    for (; table[place] != 0; place = (place + 1) & last) {
        if (((table[place] ^ (uint32_t)(hash >> 32)) & ~last) == 0) {
            int64_t position = (int64_t)(table[place] & last) - 1;
            if (same_texts(*(IsimudString *const *)(const void *)(entries + position * size), text)) {
                last_found = position;
                return position;
            }
        }
    }
    return -1;
}

static __attribute__((noinline)) int64_t find_other_key(const IsimudList *map, const char *key) {
    int64_t position = last_position(map, key);
    if (position < 0 && map->length > 0) {
        position = position_in(map, place_of(map, key, hash_of(map->element, key)));
        last_found = position < 0 ? last_found : position;
    }
    return position;
}

/* The position of the entry with a key, which is borrowed, or -1. A release puts this in the place
 * of each call, where the kind of the keys is known. */
__attribute__((always_inline)) int64_t isimud_rt_map_find(const IsimudList *map,
                                                        const IsimudElement *element,
                                                        const char *key) {
    if (has_text_keys(element)) {
        return find_text(map, element->size, *(IsimudString *const *)(const void *)key);
    }
    if (!has_word_keys(element)) {
        return find_other_key(map, key);
    }
    const char *entries = (const char *)(map + 1);
    uint64_t word, other;
    memcpy(&word, key, 8);
    if (last_found < map->length) {
        memcpy(&other, entries + last_found * element->size, 8);
        if (other == word) {
            return last_found;
        }
    }
    if (map->length == 0) {
        return -1;
    }
    uint64_t hash = hash_of_word(word);
    const uint32_t *table = (const void *)(entries + map->u.capacity * element->size);
    uint32_t last = last_place(map);
    uint32_t place = (uint32_t)hash & last;
    for (; table[place] != 0; place = (place + 1) & last) {
        if (((table[place] ^ (uint32_t)(hash >> 32)) & ~last) == 0) {
            int64_t position = (int64_t)(table[place] & last) - 1;
            memcpy(&other, entries + position * element->size, 8);
            if (other == word) {
                last_found = position;
                return position;
            }
        }
    }
    missed.word = word;
    missed.hash = hash;
    missed.is_known = 1;
    return -1;
}

/* The hash of a key that is probably the one that was just missed. */
static uint64_t hash_of_new(const IsimudElement *element, const char *key) {
    if (has_word_keys(element) && missed.is_known && memcmp(&missed.word, key, 8) == 0) {
        return missed.hash;
    }
    return hash_of(element, key);
}

/* Copies a map, or moves it to a larger one if nothing else shares it. */
static IsimudList *remake_map(IsimudList *map, const IsimudElement *element, int64_t capacity) {
    int64_t entry = element->size + 2 * (int64_t)sizeof(uint32_t);
    if (capacity > MAX_BYTES / entry || capacity > LARGEST_MAP) {
        static const char message[] = "map is too long";
        isimud_rt_panic(message, sizeof message - 1);
    }
    _Bool is_moved = map->references == 1;
    IsimudList *copy = malloc(sizeof(IsimudList) + (size_t)(capacity * entry));
    if (copy == NULL) {
        static const char message[] = "out of memory";
        isimud_rt_panic(message, sizeof message - 1);
    }
    copy->references = 1;
    copy->length = map->length;
    copy->u.capacity = capacity;
    copy->element = element;
    memcpy(copy + 1, map + 1, (size_t)(map->length * element->size));
    size_t table_size = (size_t)capacity * 2 * sizeof(uint32_t);
    if (map->length > 0 && map->u.capacity == capacity) {
        memcpy(table_of(copy), table_of(map), table_size);
    } else {
        memset(table_of(copy), 0, table_size);
        fill_table(copy);
    }
    if (is_moved) {
        free(map);
        return copy;
    }
    COUNT_OBJECT(1);
    if (element->retain != NULL) {
        for (int64_t i = 0; i < copy->length; i++) {
            element->retain(element_at(copy, i));
        }
    }
    isimud_rt_list_release(map);
    return copy;
}

/* Returns a map with the same entries that nothing else shares. */
IsimudList *isimud_rt_map_own(IsimudList *map) {
    if (map->references == 1 || map->length == 0) {
        return map;
    }
    return remake_map(map, map->element, map->u.capacity);
}

/* Where `isimud_rt_map_add` left the entry. */
PER_THREAD int64_t isimud_rt_map_position = 0;

/* Makes sure that a map has a key, whose reference it takes over. The value of a new
 * entry is all zero. Returns a map that nothing else shares. */
IsimudList *isimud_rt_map_add(IsimudList *map, const IsimudElement *element, const char *key) {
    int64_t position = last_position(map, key);
    uint64_t hash = position < 0 ? hash_of_new(element, key) : 0;
    if (position < 0 && map->length > 0) {
        position = position_in(map, place_of(map, key, hash));
    }
    if (position >= 0) {
        release_key(element, key);
        last_found = isimud_rt_map_position = position;
        return isimud_rt_map_own(map);
    }
    int64_t capacity = map->length == 0 && map->references != 1 ? 0 : map->u.capacity;
    if (map->length == capacity) {
        map = remake_map(map, element, capacity == 0 ? SMALLEST_MAP : capacity * 2);
    } else if (map->references != 1) {
        /* With the same capacity, the table stays as it is. */
        map = remake_map(map, element, capacity);
    }
    table_of(map)[place_of(map, key, hash)] = place_for(hash, map->length, last_place(map));
    char *entry = element_at(map, map->length);
    memset(entry, 0, (size_t)element->size);
    memcpy(entry, key, element->key_size == 0 ? sizeof(IsimudString *) : (size_t)element->key_size);
    last_found = map->length++;
    isimud_rt_map_position = last_found;
    return map;
}

/* Removes the entry at a position from a map that nothing else shares. */
void isimud_rt_map_remove(IsimudList *map, int64_t position) {
    const IsimudElement *element = map->element;
    char *entry = element_at(map, position);
    uint32_t *table = table_of(map);
    uint32_t last = last_place(map);
    uint32_t gap = place_of(map, entry, hash_of(element, entry));
    /* Entries after the gap move back to it, unless the place they want is after it. */
    for (uint32_t next = (gap + 1) & last; table[next] != 0; next = (next + 1) & last) {
        uint32_t wanted = (uint32_t)hash_of(element, element_at(map, position_in(map, next))) & last;
        if (((next - wanted) & last) >= ((next - gap) & last)) {
            table[gap] = table[next];
            gap = next;
        }
    }
    table[gap] = 0;
    map->length--;
    if (position < map->length) {
        for (uint64_t place = 0; place <= last; place++) {
            table[place] -= (table[place] & last) > position + 1;
        }
    }
    IsimudList *removed = NULL;
    if (element->release != NULL) {
        removed = allocate_list(NULL, element, 1);
        COUNT_OBJECT(1);
        removed->references = 1;
        removed->length = 1;
        removed->element = element;
        memcpy(removed + 1, entry, (size_t)element->size);
    }
    memmove(entry, entry + element->size, (size_t)((map->length - position) * element->size));
    /* Last, as the `drop` of an object can use the map. */
    isimud_rt_list_release(removed);
}

/* A list of the parts of the entries that start at `offset`. Takes over the map. */
static IsimudList *parts_of(IsimudList *map, const IsimudElement *element, int64_t offset) {
    IsimudList *list = &isimud_rt_empty_list;
    if (map->length > 0) {
        list = isimud_rt_list_reserve(list, element, map->length);
        for (int64_t i = 0; i < map->length; i++) {
            char *slot = element_at(list, i);
            memcpy(slot, element_at(map, i) + offset, (size_t)element->size);
            if (element->retain != NULL) {
                element->retain(slot);
            }
        }
        list->length = map->length;
    }
    isimud_rt_list_release(map);
    return list;
}

IsimudList *isimud_rt_map_keys(IsimudList *map, const IsimudElement *element) {
    return parts_of(map, element, 0);
}

IsimudList *isimud_rt_map_values(IsimudList *map, const IsimudElement *element) {
    return parts_of(map, element, map->length > 0 ? map->element->value_offset : 0);
}

/* Borrows both, like `isimud_rt_list_equals`. The order does not matter. */
int32_t isimud_rt_map_equals(const IsimudList *left, const IsimudList *right) {
    if (left == NULL || right == NULL) {
        return left == right;
    }
    if (left->length != right->length) {
        return 0;
    }
    for (int64_t i = 0; i < left->length; i++) {
        const IsimudElement *element = left->element;
        const char *entry = element_at(left, i);
        int64_t position = isimud_rt_map_find(right, right->element, entry);
        if (position < 0 || !element->equal(entry + element->value_offset,
                                            element_at(right, position) + element->value_offset)) {
            return 0;
        }
    }
    return 1;
}

/* Joins the texts of a key and a value. */
IsimudString *isimud_rt_string_from_entry(IsimudString *key, IsimudString *value) {
    return isimud_rt_string_append(isimud_rt_string_append(key, new_string(": ", 2, 2)), value);
}

/* The text of elements side by side, between two characters. */
static IsimudString *text_between(const char *open, const char *items, int64_t length,
                                const IsimudElement *element, const char *close) {
    IsimudString *text = new_string(open, 1, 16);
    for (int64_t i = 0; i < length; i++) {
        if (i > 0) {
            text = isimud_rt_string_append(text, new_string(", ", 2, 2));
        }
        text = isimud_rt_string_append(text, element->text(items + i * element->size));
    }
    return isimud_rt_string_append(text, new_string(close, 1, 1));
}

/* The same for an array or a view, whose elements have no references. */
IsimudString *isimud_rt_string_from_items(const char *items, int64_t length,
                                      const IsimudElement *element) {
    return text_between("[", items, length, element, "]");
}

int32_t isimud_rt_items_equal(const char *left, int64_t count, const char *right, int64_t other,
                            const IsimudElement *element) {
    if (count != other) {
        return 0;
    }
    for (int64_t i = 0; i < count; i++) {
        if (!same_elements(element, left + i * element->size, right + i * element->size)) {
            return 0;
        }
    }
    return 1;
}

IsimudString *isimud_rt_string_from_list(IsimudList *list) {
    IsimudString *text = text_between("[", (char *)(list + 1), list->length, list->element, "]");
    isimud_rt_list_release(list);
    return text;
}

IsimudString *isimud_rt_string_from_map(IsimudList *map) {
    IsimudString *text = text_between("{", (char *)(map + 1), map->length, map->element, "}");
    isimud_rt_list_release(map);
    return text;
}

/* Errors of the runtime. A function that failed leaves its error here, and the
 * program takes it right after the call. The result then has no references. */
static PER_THREAD IsimudString *failure = NULL;

IsimudList *isimud_rt_error(IsimudString *text);

IsimudList *isimud_rt_take_error(void) {
    if (failure == NULL) {
        return NULL;
    }
    IsimudList *error = isimud_rt_error(failure);
    failure = NULL;
    return error;
}

static IsimudString *text_of(const char *text) {
    int64_t length = (int64_t)strlen(text);
    return new_string(text, length, length);
}

/* Fails with `before "value" after`. */
static void fail_about(const char *before, IsimudString *value, IsimudString *after) {
    IsimudString *error = isimud_rt_string_append(text_of(before), isimud_rt_string_quote(value));
    failure = isimud_rt_string_append(error, after);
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

static void fail_to_convert(IsimudString *string, const char *type, int64_t type_length) {
    IsimudString *after = isimud_rt_string_append(text_of(" to `"), new_string(type, type_length, type_length));
    fail_about("cannot convert ", string, isimud_rt_string_append(after, text_of("`")));
}

/* `lowest` is the distance from zero that negative numbers may have. The result has the
 * bits of the number. */
static Wide parse_whole(IsimudString *string, Wide lowest, Wide max, const char *type,
                        int64_t type_length) {
    const char *at = string->bytes;
    const char *end = at + string->length;
    trim(&at, &end);
    int negative = at < end && *at == '-';
    if (at < end && (*at == '-' || *at == '+')) {
        at++;
    }
    Wide limit = negative ? lowest : max;
    Wide last_digit;
    Wide limit_of_start = divide_wide(limit, 10, &last_digit);
    Wide number = 0;
    int is_valid = at < end;
    for (; is_valid && at < end; at++) {
        uint64_t digit = (uint64_t)(*at - '0');
        is_valid = is_digit(*at) && number <= limit_of_start && digit <= limit - number * 10;
        number = number * 10 + digit;
    }
    if (!is_valid) {
        fail_to_convert(string, type, type_length);
        return 0;
    }
    isimud_rt_string_release(string);
    return negative ? 0 - number : number;
}

/* `max` is unsigned, for `u64`. */
int64_t isimud_rt_int_from_string(IsimudString *string, int64_t min, uint64_t max, const char *type,
                                int64_t type_length) {
    return (int64_t)(uint64_t)parse_whole(string, 0 - (uint64_t)min, max, type, type_length);
}

int32_t isimud_rt_i128_from_string(Wide *out, IsimudString *string, const char *type,
                                 int64_t type_length) {
    Wide lowest = (Wide)1 << 127;
    *out = parse_whole(string, lowest, lowest - 1, type, type_length);
    return 0;
}

int32_t isimud_rt_u128_from_string(Wide *out, IsimudString *string, const char *type,
                                 int64_t type_length) {
    *out = parse_whole(string, 0, ~(Wide)0, type, type_length);
    return 0;
}

/* Takes what `format_float` writes, and what programs do. `strtod` alone would
 * also take hexadecimal numbers and other names. */
static double parse_float(IsimudString *string, _Bool is_f32, const char *type,
                          int64_t type_length) {
    const char *at = string->bytes;
    const char *end = at + string->length;
    trim(&at, &end);
    size_t length = (size_t)(end - at);
    char *text = malloc(length + 1);
    if (text == NULL) {
        static const char message[] = "out of memory";
        isimud_rt_panic(message, sizeof message - 1);
    }
    memcpy(text, at, length);
    text[length] = 0;
    const char *digits = *text == '-' || *text == '+' ? text + 1 : text;
    int is_valid = strcmp(digits, "inf") == 0 || strcmp(digits, "nan") == 0 ||
                   (*digits != 0 && strspn(digits, "0123456789.eE+-") == strlen(digits));
    char *rest = text;
    double number = !is_valid ? 0 : is_f32 ? strtof(text, &rest) : strtod(text, &rest);
    is_valid = is_valid && rest == text + length;
    free(text);
    if (!is_valid) {
        fail_to_convert(string, type, type_length);
        return 0;
    }
    isimud_rt_string_release(string);
    return number;
}

double isimud_rt_float_from_string(IsimudString *string, const char *type, int64_t type_length) {
    return parse_float(string, 0, type, type_length);
}

float isimud_rt_f32_from_string(IsimudString *string, const char *type, int64_t type_length) {
    return (float)parse_float(string, 1, type, type_length);
}

/* A `decimal`: `coefficient / 10^scale`, with at most 38 digits and a scale from 0 to 38. The
 * coefficient is a signed number of 128 bits. The compiler knows this layout, and gives the parts
 * one by one. */
typedef struct {
    uint64_t low, high;
    int64_t scale;
} IsimudDecimal;

enum { DECIMAL_DIGITS = 38, DECIMAL_TEXT_SIZE = 48 };

/* What the functions that make a `decimal` return. */
enum { DECIMAL_OK, DECIMAL_OVERFLOW, DECIMAL_BY_ZERO };

/* A whole number of 448 bits, the lowest part first. That is enough for the largest one, a
 * coefficient times 10^77 in a division. */
enum { BIG_PARTS = 14 };
typedef struct {
    uint32_t parts[BIG_PARTS];
} Big;

static Big big_of(Wide value) {
    Big big = {{0}};
    for (int i = 0; i < 4; i++) {
        big.parts[i] = (uint32_t)(value >> 32 * i);
    }
    return big;
}

static Wide wide_of_big(const Big *big) {
    Wide value = 0;
    for (int i = 3; i >= 0; i--) {
        value = value << 32 | big->parts[i];
    }
    return value;
}

/* How many parts matter. */
static int big_length(const Big *big) {
    int length = BIG_PARTS;
    while (length > 0 && big->parts[length - 1] == 0) {
        length--;
    }
    return length;
}

static int big_compare(const Big *left, const Big *right) {
    for (int i = BIG_PARTS - 1; i >= 0; i--) {
        if (left->parts[i] != right->parts[i]) {
            return left->parts[i] < right->parts[i] ? -1 : 1;
        }
    }
    return 0;
}

static void big_multiply(Big *big, uint32_t factor, uint32_t plus) {
    uint64_t carry = plus;
    for (int i = 0; i < BIG_PARTS; i++) {
        carry += (uint64_t)big->parts[i] * factor;
        big->parts[i] = (uint32_t)carry;
        carry >>= 32;
    }
}

static void big_shift(Big *big, int64_t places) {
    for (; places >= 9; places -= 9) {
        big_multiply(big, 1000000000, 0);
    }
    for (; places > 0; places--) {
        big_multiply(big, 10, 0);
    }
}

/* Returns the rest. */
static uint32_t big_divide_small(Big *big, uint32_t divisor) {
    uint64_t rest = 0;
    for (int i = BIG_PARTS - 1; i >= 0; i--) {
        rest = rest << 32 | big->parts[i];
        big->parts[i] = (uint32_t)(rest / divisor);
        rest %= divisor;
    }
    return (uint32_t)rest;
}

static void big_add(Big *big, const Big *other) {
    uint64_t carry = 0;
    for (int i = 0; i < BIG_PARTS; i++) {
        carry += (uint64_t)big->parts[i] + other->parts[i];
        big->parts[i] = (uint32_t)carry;
        carry >>= 32;
    }
}

/* `other` is not larger. */
static void big_subtract(Big *big, const Big *other) {
    int64_t borrow = 0;
    for (int i = 0; i < BIG_PARTS; i++) {
        borrow += (int64_t)big->parts[i] - other->parts[i];
        big->parts[i] = (uint32_t)borrow;
        borrow >>= 32;
    }
}

/* Leaves the rest in `left` and returns the quotient. `right` is not zero. */
static Big big_divide(Big *left, const Big *right) {
    Big quotient = {{0}};
    int count = big_length(right);
    if (count == 1) {
        quotient = *left;
        *left = big_of(big_divide_small(&quotient, right->parts[0]));
        return quotient;
    }
    /* Division by hand, with parts as digits. The first digit of the divisor is made large, so
     * that guesses are at most two too high. */
    int shift = __builtin_clz(right->parts[count - 1]);
    uint32_t divisor[BIG_PARTS], rest[BIG_PARTS + 1];
    for (int i = 0; i < count; i++) {
        uint64_t below = i > 0 ? right->parts[i - 1] : 0;
        divisor[i] = (uint32_t)(((uint64_t)right->parts[i] << 32 | below) << shift >> 32);
    }
    for (int i = 0; i <= BIG_PARTS; i++) {
        uint64_t above = i < BIG_PARTS ? left->parts[i] : 0;
        uint64_t below = i > 0 ? left->parts[i - 1] : 0;
        rest[i] = (uint32_t)((above << 32 | below) << shift >> 32);
    }
    uint64_t first = divisor[count - 1], second = divisor[count - 2];
    for (int at = BIG_PARTS - count; at >= 0; at--) {
        uint64_t start = (uint64_t)rest[at + count] << 32 | rest[at + count - 1];
        uint64_t guess = start / first, over = start % first;
        while (guess >> 32 != 0 || guess * second > (over << 32 | rest[at + count - 2])) {
            guess--;
            over += first;
            if (over >> 32 != 0) {
                break;
            }
        }
        int64_t borrow = 0;
        uint64_t carry = 0;
        for (int i = 0; i < count; i++) {
            carry += guess * divisor[i];
            borrow += (int64_t)rest[at + i] - (int64_t)(uint32_t)carry;
            rest[at + i] = (uint32_t)borrow;
            borrow >>= 32;
            carry >>= 32;
        }
        borrow += (int64_t)rest[at + count] - (int64_t)carry;
        rest[at + count] = (uint32_t)borrow;
        if (borrow < 0) {
            guess--;
            carry = 0;
            for (int i = 0; i < count; i++) {
                carry += (uint64_t)rest[at + i] + divisor[i];
                rest[at + i] = (uint32_t)carry;
                carry >>= 32;
            }
            rest[at + count] += (uint32_t)carry;
        }
        quotient.parts[at] = (uint32_t)guess;
    }
    for (int i = 0; i < BIG_PARTS; i++) {
        uint64_t both = (uint64_t)rest[i + 1] << 32 | rest[i];
        left->parts[i] = (uint32_t)(both >> shift);
    }
    return quotient;
}

/* 10^38, the first number with too many digits. */
static Wide decimal_limit(void) {
    return (Wide)10000000000000000000u * 10000000000000000000u;
}

static int32_t put_decimal(IsimudDecimal *out, Wide size, _Bool is_negative, int64_t scale) {
    if (is_negative) {
        size = 0 - size;
    }
    *out = (IsimudDecimal){(uint64_t)size, (uint64_t)(size >> 64), scale};
    return DECIMAL_OK;
}

/* Rounds to what fits, and halves to the even neighbor. `has_more` tells that the exact number is
 * a little larger. `is_exact`, which can be null, is set to whether nothing was left out. */
static int32_t finish_decimal(IsimudDecimal *out, Big size, _Bool is_negative, int64_t scale,
                              _Bool has_more, _Bool *is_exact) {
    Big limit = big_of(decimal_limit());
    uint32_t last = 0;
    _Bool has_rest = has_more, is_over = 0;
    for (;;) {
        while ((is_over = big_compare(&size, &limit) >= 0) || scale > DECIMAL_DIGITS) {
            if (scale == 0) {
                return DECIMAL_OVERFLOW;
            }
            if (!is_over && last == 0 && big_length(&size) == 0) {
                /* Only zeros follow. */
                scale = DECIMAL_DIGITS;
                break;
            }
            has_rest |= last != 0;
            last = big_divide_small(&size, 10);
            scale--;
        }
        if (is_exact != NULL) {
            *is_exact = last == 0 && !has_rest;
        }
        if (last < 5 || (last == 5 && !has_rest && size.parts[0] % 2 == 0)) {
            break;
        }
        /* It can have one more digit now, which is followed by zeros alone. */
        Big one = big_of(1);
        big_add(&size, &one);
        last = 0;
        has_rest = 0;
        is_exact = NULL;
    }
    return put_decimal(out, wide_of_big(&size), is_negative, scale);
}

static int32_t add_decimals(IsimudDecimal *out, Wide left, int64_t left_scale, Wide right,
                            int64_t right_scale) {
    if (left_scale == right_scale) {
        /* Each has 127 bits, so the sum fits. */
        _Bool is_negative;
        Wide size = distance_from_zero(left + right, &is_negative);
        if (size < decimal_limit()) {
            return put_decimal(out, size, is_negative, left_scale);
        }
    }
    _Bool left_negative, right_negative;
    Big a = big_of(distance_from_zero(left, &left_negative));
    Big b = big_of(distance_from_zero(right, &right_negative));
    int64_t scale = left_scale > right_scale ? left_scale : right_scale;
    big_shift(&a, scale - left_scale);
    big_shift(&b, scale - right_scale);
    if (left_negative == right_negative) {
        big_add(&a, &b);
        return finish_decimal(out, a, left_negative, scale, 0, NULL);
    }
    if (big_compare(&a, &b) >= 0) {
        big_subtract(&a, &b);
        return finish_decimal(out, a, left_negative, scale, 0, NULL);
    }
    big_subtract(&b, &a);
    return finish_decimal(out, b, right_negative, scale, 0, NULL);
}

int32_t isimud_rt_decimal_add(IsimudDecimal *out, uint64_t a, uint64_t b, int64_t left_scale,
                            uint64_t c, uint64_t d, int64_t right_scale) {
    return add_decimals(out, wide_of(a, b), left_scale, wide_of(c, d), right_scale);
}

int32_t isimud_rt_decimal_sub(IsimudDecimal *out, uint64_t a, uint64_t b, int64_t left_scale,
                            uint64_t c, uint64_t d, int64_t right_scale) {
    return add_decimals(out, wide_of(a, b), left_scale, 0 - wide_of(c, d), right_scale);
}

int32_t isimud_rt_decimal_mul(IsimudDecimal *out, uint64_t a, uint64_t b, int64_t left_scale,
                            uint64_t c, uint64_t d, int64_t right_scale) {
    _Bool left_negative, right_negative;
    Wide left = distance_from_zero(wide_of(a, b), &left_negative);
    Wide right = distance_from_zero(wide_of(c, d), &right_negative);
    _Bool is_negative = left_negative != right_negative;
    int64_t scale = left_scale + right_scale;
    if ((left | right) >> 63 == 0 && scale <= DECIMAL_DIGITS) {
        /* At most 126 bits, which are less than 38 digits. */
        return put_decimal(out, (Wide)(uint64_t)left * (uint64_t)right, is_negative, scale);
    }
    Big size = {{0}};
    for (int i = 3; i >= 0; i--) {
        /* The part so far moves up by 32 bits. */
        memmove(size.parts + 1, size.parts, sizeof size.parts - sizeof *size.parts);
        size.parts[0] = 0;
        Big part = big_of(left);
        big_multiply(&part, (uint32_t)(right >> 32 * i), 0);
        big_add(&size, &part);
    }
    return finish_decimal(out, size, is_negative, scale, 0, NULL);
}

static int count_digits(Wide value) {
    int count = 0;
    for (Wide limit = 1; count < DECIMAL_DIGITS && value >= limit; limit *= 10) {
        count++;
    }
    return count;
}

/* Exact if 38 digits are enough. As in Python, the result then has as many digits after the point
 * as it needs, but not fewer than the left side has more than the right one. */
int32_t isimud_rt_decimal_div(IsimudDecimal *out, uint64_t a, uint64_t b, int64_t left_scale,
                            uint64_t c, uint64_t d, int64_t right_scale) {
    _Bool left_negative, right_negative;
    Wide left = distance_from_zero(wide_of(a, b), &left_negative);
    Wide right = distance_from_zero(wide_of(c, d), &right_negative);
    if (right == 0) {
        return DECIMAL_BY_ZERO;
    }
    int64_t wanted = left_scale > right_scale ? left_scale - right_scale : 0;
    if (left == 0) {
        return put_decimal(out, 0, 0, wanted);
    }
    /* One more digit than fits, so that the rest only tells how to round. */
    int64_t places = DECIMAL_DIGITS + 1 + count_digits(right) - count_digits(left);
    if (places < right_scale - left_scale) {
        places = right_scale - left_scale;
    }
    Big rest = big_of(left), divisor = big_of(right);
    big_shift(&rest, places);
    Big quotient = big_divide(&rest, &divisor);
    int64_t scale = left_scale - right_scale + places;
    _Bool has_more = big_length(&rest) != 0;
    while (!has_more && scale > wanted) {
        Big shorter = quotient;
        if (big_divide_small(&shorter, 10) != 0) {
            break;
        }
        quotient = shorter;
        scale--;
    }
    return finish_decimal(out, quotient, left_negative != right_negative, scale, has_more, NULL);
}

/* The quotient without its fraction, and what is left of the left side, both without a sign. */
static Big divide_whole(Wide left, int64_t left_scale, Wide right, int64_t right_scale, Big *rest,
                        Big *divisor, int64_t *scale) {
    *scale = left_scale > right_scale ? left_scale : right_scale;
    *rest = big_of(left);
    *divisor = big_of(right);
    big_shift(rest, *scale - left_scale);
    big_shift(divisor, *scale - right_scale);
    return big_divide(rest, divisor);
}

static int32_t remainder_of(IsimudDecimal *out, Wide left, int64_t left_scale, Wide right,
                            int64_t right_scale, _Bool rounds_down) {
    _Bool left_negative, right_negative;
    left = distance_from_zero(left, &left_negative);
    right = distance_from_zero(right, &right_negative);
    if (right == 0) {
        return DECIMAL_BY_ZERO;
    }
    Big rest, divisor;
    int64_t scale;
    divide_whole(left, left_scale, right, right_scale, &rest, &divisor, &scale);
    if (rounds_down && left_negative != right_negative && big_length(&rest) != 0) {
        big_subtract(&divisor, &rest);
        return finish_decimal(out, divisor, right_negative, scale, 0, NULL);
    }
    return finish_decimal(out, rest, left_negative, scale, 0, NULL);
}

int32_t isimud_rt_decimal_rem(IsimudDecimal *out, uint64_t a, uint64_t b, int64_t left_scale,
                            uint64_t c, uint64_t d, int64_t right_scale) {
    return remainder_of(out, wide_of(a, b), left_scale, wide_of(c, d), right_scale, 0);
}

int32_t isimud_rt_decimal_floor_rem(IsimudDecimal *out, uint64_t a, uint64_t b, int64_t left_scale,
                                  uint64_t c, uint64_t d, int64_t right_scale) {
    return remainder_of(out, wide_of(a, b), left_scale, wide_of(c, d), right_scale, 1);
}

int32_t isimud_rt_decimal_floor_div(IsimudDecimal *out, uint64_t a, uint64_t b, int64_t left_scale,
                                  uint64_t c, uint64_t d, int64_t right_scale) {
    _Bool left_negative, right_negative;
    Wide left = distance_from_zero(wide_of(a, b), &left_negative);
    Wide right = distance_from_zero(wide_of(c, d), &right_negative);
    if (right == 0) {
        return DECIMAL_BY_ZERO;
    }
    Big rest, divisor;
    int64_t scale;
    Big quotient =
        divide_whole(left, left_scale, right, right_scale, &rest, &divisor, &scale);
    _Bool is_negative = left_negative != right_negative;
    if (is_negative && big_length(&rest) != 0) {
        Big one = big_of(1);
        big_add(&quotient, &one);
    }
    return finish_decimal(out, quotient, is_negative, 0, 0, NULL);
}

/* Below zero if the left one is smaller, and above if it is larger. */
int32_t isimud_rt_decimal_compare(uint64_t a, uint64_t b, int64_t left_scale, uint64_t c, uint64_t d,
                                int64_t right_scale) {
    _Bool left_negative, right_negative;
    Wide left = distance_from_zero(wide_of(a, b), &left_negative);
    Wide right = distance_from_zero(wide_of(c, d), &right_negative);
    if (left_negative != right_negative) {
        return left_negative ? -1 : 1;
    }
    int order;
    if (left_scale == right_scale) {
        order = left < right ? -1 : left > right;
    } else {
        int64_t scale = left_scale > right_scale ? left_scale : right_scale;
        Big first = big_of(left), second = big_of(right);
        big_shift(&first, scale - left_scale);
        big_shift(&second, scale - right_scale);
        order = big_compare(&first, &second);
    }
    return left_negative ? -order : order;
}

/* `is_signed` tells what the highest bit means. */
int32_t isimud_rt_decimal_from_whole(IsimudDecimal *out, uint64_t low, uint64_t high,
                                   int32_t is_signed) {
    _Bool is_negative = 0;
    Wide size = wide_of(low, high);
    if (is_signed) {
        size = distance_from_zero(size, &is_negative);
    }
    return size < decimal_limit() ? put_decimal(out, size, is_negative, 0) : DECIMAL_OVERFLOW;
}

/* Without the fraction. */
int32_t isimud_rt_whole_from_decimal(Wide *out, uint64_t low, uint64_t high, int64_t scale) {
    _Bool is_negative;
    Wide size = distance_from_zero(wide_of(low, high), &is_negative), digit;
    for (; scale > 0 && size != 0; scale--) {
        size = divide_wide(size, 10, &digit);
    }
    *out = is_negative ? 0 - size : size;
    return 0;
}

/* Reads a number such as `-12.50` or `1.5e-3`. Returns 0 if it is something else or does not fit.
 * `is_exact` is set to whether no digit was left out. */
static _Bool read_decimal(const char *at, const char *end, IsimudDecimal *out, _Bool *is_exact) {
    _Bool is_negative = at < end && *at == '-';
    if (at < end && (*at == '-' || *at == '+')) {
        at++;
    }
    Wide size = 0;
    /* `scale` has no limit yet. The numbers stay far below that of its type. */
    int64_t scale = 0;
    _Bool has_digits = 0, has_point = 0, left_out = 0;
    for (; at < end && (is_digit(*at) || (*at == '.' && !has_point)); at++) {
        if (*at == '.') {
            has_point = 1;
            continue;
        }
        has_digits = 1;
        if (size >= decimal_limit() / 10) {
            /* This digit and all that follow have no room. */
            left_out |= *at != '0';
            scale -= !has_point;
            continue;
        }
        size = size * 10 + (uint64_t)(*at - '0');
        scale += has_point;
    }
    if (!has_digits) {
        return 0;
    }
    if (at < end && (*at == 'e' || *at == 'E')) {
        at++;
        _Bool goes_down = at < end && *at == '-';
        if (at < end && (*at == '-' || *at == '+')) {
            at++;
        }
        if (at == end) {
            return 0;
        }
        int64_t exponent = 0;
        for (; at < end && is_digit(*at); at++) {
            if (exponent < 1000000) {
                exponent = exponent * 10 + (*at - '0');
            }
        }
        scale += goes_down ? exponent : -exponent;
    }
    if (at != end) {
        return 0;
    }
    for (; scale < 0 && size != 0; scale++) {
        if (size >= decimal_limit() / 10) {
            return 0;
        }
        size *= 10;
    }
    if (scale < 0) {
        scale = 0;
    }
    if (finish_decimal(out, big_of(size), is_negative, scale, left_out, is_exact) != DECIMAL_OK) {
        return 0;
    }
    return 1;
}

static int format_decimal(uint64_t low, uint64_t high, int64_t scale, char *out) {
    char digits[WIDE_TEXT_SIZE];
    _Bool is_negative;
    Wide size = distance_from_zero(wide_of(low, high), &is_negative);
    int start = format_wide(size, 0, digits), count = WIDE_TEXT_SIZE - start, length = 0;
    if (is_negative) {
        out[length++] = '-';
    }
    int whole = count - (int)scale;
    if (whole <= 0) {
        out[length++] = '0';
    }
    for (int i = whole <= 0 ? whole : 0; i < count; i++) {
        if (i == whole) {
            out[length++] = '.';
        }
        out[length++] = i < 0 ? '0' : digits[start + i];
    }
    return length;
}

void isimud_rt_print_decimal(uint64_t low, uint64_t high, int64_t scale) {
    char text[DECIMAL_TEXT_SIZE];
    fwrite(text, 1, (size_t)format_decimal(low, high, scale, text), stdout);
}

/* The nearest number, as if it was written in the program. */
double isimud_rt_double_from_decimal(uint64_t low, uint64_t high, int64_t scale) {
    char text[DECIMAL_TEXT_SIZE];
    text[format_decimal(low, high, scale, text)] = 0;
    return strtod(text, NULL);
}

float isimud_rt_float_from_decimal(uint64_t low, uint64_t high, int64_t scale) {
    char text[DECIMAL_TEXT_SIZE];
    text[format_decimal(low, high, scale, text)] = 0;
    return strtof(text, NULL);
}

/* The digits that the number is written with, so 0.1 is exactly that. */
static int32_t decimal_from_float(IsimudDecimal *out, double value, _Bool is_f32) {
    char text[FLOAT_TEXT_SIZE];
    _Bool is_exact;
    if (!isfinite(value)) {
        return DECIMAL_OVERFLOW;
    }
    int length = format_float(value, is_f32, text);
    /* A `float` writes whole numbers with a `.0`, which is no digit of theirs. */
    if (length > 2 && memcmp(text + length - 2, ".0", 2) == 0) {
        length -= 2;
    }
    return read_decimal(text, text + length, out, &is_exact) ? DECIMAL_OK : DECIMAL_OVERFLOW;
}

int32_t isimud_rt_decimal_from_double(IsimudDecimal *out, double value) {
    return decimal_from_float(out, value, 0);
}

int32_t isimud_rt_decimal_from_f32(IsimudDecimal *out, float value) {
    return decimal_from_float(out, value, 1);
}

/* Leaves at most so many digits after the point, or zeros before it if `places` is negative.
 * Halves go to the even neighbor. */
void isimud_rt_math_shorten(IsimudDecimal *value, int64_t places) {
    if (value->scale <= places) {
        return;
    }
    _Bool is_negative;
    Wide size = distance_from_zero(wide_of(value->low, value->high), &is_negative);
    Wide last = 0;
    _Bool has_rest = 0;
    int64_t scale = value->scale;
    for (; scale > places && (size != 0 || last != 0); scale--) {
        has_rest |= last != 0;
        size = divide_wide(size, 10, &last);
    }
    size += last > 5 || (last == 5 && (has_rest || size % 2 != 0));
    if (size == 0) {
        scale = places;
    }
    for (; scale < 0 && size != 0; scale++) {
        if (size >= decimal_limit() / 10) {
            static const char message[] = "decimal overflow";
            isimud_rt_panic(message, sizeof message - 1);
        }
        size *= 10;
    }
    put_decimal(value, size, is_negative, scale < 0 ? 0 : scale);
}

IsimudString *isimud_rt_string_from_decimal(uint64_t low, uint64_t high, int64_t scale) {
    char text[DECIMAL_TEXT_SIZE];
    int length = format_decimal(low, high, scale, text);
    return new_string(text, length, length);
}

/* Never leaves out a digit. */
int32_t isimud_rt_decimal_from_string(IsimudDecimal *out, IsimudString *string, const char *type,
                                    int64_t type_length) {
    const char *at = string->bytes;
    const char *end = at + string->length;
    trim(&at, &end);
    _Bool is_exact = 0;
    *out = (IsimudDecimal){0, 0, 0};
    if (!read_decimal(at, end, out, &is_exact) || !is_exact) {
        fail_to_convert(string, type, type_length);
        return 0;
    }
    isimud_rt_string_release(string);
    return 0;
}

/* The functions of `std.io`, declared in library/std/io.imud. */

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
static IsimudString *grow(IsimudString *string) {
    return string->length < room_of(string) ? string : allocate(string, room_of(string) * 2);
}

#ifdef _WIN32
/* The next part of what is typed in a console, or 0 at its end. The C library would give
 * letters outside ASCII in the encoding of the console, or not at all. */
static wchar_t next_typed(HANDLE console) {
    static wchar_t typed[512];
    static DWORD count = 0;
    static DWORD at = 0;
    static int is_line_start = 1;
    if (at == count) {
        at = 0;
        if (!ReadConsoleW(console, typed, sizeof typed / sizeof *typed, &count, NULL)) {
            count = 0;
        }
        if (count == 0) {
            return 0;
        }
    }
    /* Ctrl+Z at the start of a line ends the input. */
    if (is_line_start && typed[at] == 26) {
        at = count;
        return 0;
    }
    is_line_start = typed[at] == L'\n';
    return typed[at++];
}
#endif

/* The next byte of the input, or EOF. */
static int next_byte(void) {
#ifdef _WIN32
    static char bytes[4];
    static int count = 0;
    static int at = 0;
    HANDLE console = GetStdHandle(STD_INPUT_HANDLE);
    DWORD mode;
    if (at < count) {
        return (unsigned char)bytes[at++];
    }
    if (GetConsoleMode(console, &mode)) {
        wchar_t typed[2] = {next_typed(console), 0};
        if (typed[0] == 0) {
            return EOF;
        }
        int is_pair = IS_HIGH_SURROGATE(typed[0]);
        if (is_pair) {
            typed[1] = next_typed(console);
        }
        /* Half a pair alone becomes U+FFFD. */
        count = WideCharToMultiByte(CP_UTF8, 0, typed, is_pair ? 2 : 1, bytes, sizeof bytes, NULL,
                                    NULL);
        at = 0;
        return count > 0 ? (unsigned char)bytes[at++] : EOF;
    }
#endif
    return getc(stdin);
}

IsimudString *isimud_rt_io_read_line(void) {
    /* Even if the output is not a terminal, a question comes before its answer. */
    fflush(stdout);
    IsimudString *line = new_string("", 0, 64);
    int byte;
    LOCK(input_mutex);
    while ((byte = next_byte()) != EOF && byte != '\n') {
        line = grow(line);
        line->bytes[line->length++] = (char)byte;
    }
    UNLOCK(input_mutex);
    const char *problem = NULL;
    if (byte == EOF && ferror(stdin)) {
        problem = "cannot read the input";
    } else if (byte == EOF && line->length == 0) {
        problem = "there is no more input";
    } else if (!is_utf8(line->bytes, line->length)) {
        problem = "the input is not UTF-8 text";
    }
    if (problem != NULL) {
        isimud_rt_string_release(line);
        failure = text_of(problem);
        return NULL;
    }
    if (byte == '\n' && line->length > 0 && line->bytes[line->length - 1] == '\r') {
        line->length--;
    }
    return line;
}

IsimudString *isimud_rt_io_input(IsimudString *prompt) {
    fwrite(prompt->bytes, 1, (size_t)prompt->length, stdout);
    isimud_rt_string_release(prompt);
    return isimud_rt_io_read_line();
}

/* Fails with `cannot read "path": reason`. */
static void fail_with_file(const char *action, IsimudString *path, const char *reason) {
    fail_about(action, path, isimud_rt_string_append(text_of(": "), text_of(reason)));
}

/* How the system writes the name of a file. */
#ifdef _WIN32
typedef wchar_t PathCharacter;
#else
typedef char PathCharacter;
#endif

/* A path with `ending` after it, for the system. `free` releases it. If there is none,
 * returns NULL with the reason in `reason`. */
static PathCharacter *system_path(IsimudString *path, const char *ending, const char **reason) {
    if (memchr(path->bytes, 0, (size_t)path->length) != NULL) {
        *reason = "a path cannot contain a zero byte";
        return NULL;
    }
    size_t length = (size_t)path->length;
    size_t size = length + strlen(ending) + 1;
    char *name = malloc(size);
    PathCharacter *result = NULL;
    if (name != NULL) {
        memcpy(name, path->bytes, length);
        memcpy(name + length, ending, size - length);
#ifdef _WIN32
        /* The functions that take `char` would not read the name as UTF-8. */
        int count = MultiByteToWideChar(CP_UTF8, 0, name, -1, NULL, 0);
        result = malloc((size_t)count * sizeof(wchar_t));
        if (result != NULL) {
            MultiByteToWideChar(CP_UTF8, 0, name, -1, result, count);
        }
        free(name);
#else
        result = name;
#endif
    }
    if (result == NULL) {
        *reason = strerror(ENOMEM);
    }
    return result;
}

/* Opens a file, or returns NULL with the reason in `reason`. */
static FILE *open_file(IsimudString *path, const char *mode, const char **reason) {
    PathCharacter *name = system_path(path, "", reason);
    if (name == NULL) {
        return NULL;
    }
#ifdef _WIN32
    wchar_t wide_mode[3] = {(wchar_t)mode[0], L'b', 0};
    FILE *file = _wfopen(name, wide_mode);
#else
    FILE *file = fopen(name, mode);
    if (file != NULL) {
        /* Programs that this one starts have nothing to do with it. */
        (void)fcntl(fileno(file), F_SETFD, FD_CLOEXEC);
    }
#endif
    if (file == NULL) {
        *reason = strerror(errno);
    }
    free(name);
    return file;
}

IsimudString *isimud_rt_io_read_file(IsimudString *path) {
    const char *reason = NULL;
    IsimudString *text = NULL;
    FILE *file = open_file(path, "rb", &reason);
    if (file != NULL) {
        text = new_string("", 0, 4096);
        size_t count;
        do {
            text = grow(text);
            count = fread(text->bytes + text->length, 1, (size_t)(room_of(text) - text->length), file);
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
        isimud_rt_string_release(text);
        fail_with_file("cannot read ", path, reason);
        return NULL;
    }
    isimud_rt_string_release(path);
    return text;
}

/* What the elements of a list of strings need, like the code the compiler emits. */
static void retain_element(const char *slot) {
    isimud_rt_string_retain(*(IsimudString *const *)slot);
}

static void release_element(const char *slot) {
    isimud_rt_string_release(*(IsimudString *const *)slot);
}

#ifdef ISIMUD_RT_THREADS
void isimud_rt_string_move(IsimudString **slot);

static void move_element(char *slot) {
    isimud_rt_string_move((IsimudString **)(void *)slot);
}
#else
#define move_element NULL
#endif

static IsimudString *quote_element(const char *slot) {
    retain_element(slot);
    return isimud_rt_string_quote(*(IsimudString *const *)slot);
}

static const IsimudElement STRING_ELEMENT = {sizeof(IsimudString *), retain_element, release_element,
                                           quote_element, KIND_STRING, NULL, 0, 0, NULL, 0, NULL,
                                           move_element, NULL};

static IsimudString *quote_char_element(const char *slot) {
    return isimud_rt_string_quote_char(*(const uint32_t *)slot);
}

static const IsimudElement CHAR_ELEMENT = {sizeof(uint32_t), NULL, NULL, quote_char_element,
                                         KIND_CHAR, NULL, 0, 0, NULL, 0, NULL, NULL, NULL};

/* An error is a list with a single element, whose `IsimudElement` tells the type. */
IsimudList *isimud_rt_error(IsimudString *text) {
    IsimudList *error = isimud_rt_list_reserve(&isimud_rt_empty_list, &STRING_ELEMENT, 1);
    memcpy(element_at(error, 0), &text, sizeof text);
    error->length = 1;
    return error;
}

/* The text of the value in an `any` that is a part of another value, or of an object, which
 * can be null. Takes it over. */
IsimudString *isimud_rt_string_from_any(IsimudList *value) {
    if (value == NULL) return text_of("null");
    IsimudString *text = value->element->text(element_at(value, 0));
    isimud_rt_list_release(value);
    return text;
}

/* Takes over the error, or an `any`, which is kept in the same way. A text comes without
 * quotes. */
IsimudString *isimud_rt_string_from_error(IsimudList *error) {
    IsimudString *text;
    if (error->element->kind == KIND_STRING) {
        memcpy(&text, element_at(error, 0), sizeof text);
        isimud_rt_string_retain(text);
    } else if (error->element->kind == KIND_CHAR) {
        text = isimud_rt_string_from_char(*(const uint32_t *)(const void *)element_at(error, 0));
    } else {
        text = error->element->text(element_at(error, 0));
    }
    isimud_rt_list_release(error);
    return text;
}

/* Ends the program if its `main` returned an error. NULL means there is none. */
void isimud_rt_unhandled(IsimudList *error) {
    if (error == NULL) {
        return;
    }
    IsimudString *text = isimud_rt_string_from_error(error);
    lock_errors();
    fflush(stdout);
    fputs("unhandled error: ", stderr);
    fwrite(text->bytes, 1, (size_t)text->length, stderr);
    fwrite(raised_at, 1, (size_t)raised_at_length, stderr);
    fputc('\n', stderr);
    fflush(stderr);
    _Exit(101);
}

/* Adds a new string with these bytes to a list. */
static IsimudList *add_text(IsimudList *list, const char *start, const char *end) {
    list = isimud_rt_list_reserve(list, &STRING_ELEMENT, 1);
    IsimudString **slot = (IsimudString **)element_at(list, list->length);
    *slot = new_string(start, end - start, end - start);
    list->length++;
    return list;
}

IsimudList *isimud_rt_io_read_lines(IsimudString *path) {
    IsimudString *text = isimud_rt_io_read_file(path);
    if (text == NULL) {
        return NULL;
    }
    IsimudList *lines = &isimud_rt_empty_list;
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
    isimud_rt_string_release(text);
    return lines;
}

static void write_to(IsimudString *path, IsimudString *text, const char *mode) {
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
    isimud_rt_string_release(text);
    if (reason != NULL) {
        fail_with_file("cannot write ", path, reason);
        return;
    }
    isimud_rt_string_release(path);
}

void isimud_rt_io_write_file(IsimudString *path, IsimudString *text) {
    write_to(path, text, "wb");
}

void isimud_rt_io_append_file(IsimudString *path, IsimudString *text) {
    write_to(path, text, "ab");
}

/* The files that the program opened. It only knows their numbers, so that using one that
 * was closed is an error and nothing worse. A number is never used again. */
typedef struct {
    int64_t id;
    FILE *file;
    /* How many threads are reading or writing it now. */
    int64_t users;
    /* Whether it was closed meanwhile, so that the last of them has to do it. */
    _Bool is_closed;
} ProgramFile;

enum { STDIN_ID, STDOUT_ID, FIRST_FILE_ID };

static ProgramFile *open_files = NULL;
static size_t open_count = 0;
static size_t open_room = 0;

int64_t isimud_rt_io_stdin(void) {
    return STDIN_ID;
}

int64_t isimud_rt_io_stdout(void) {
    return STDOUT_ID;
}

static int64_t add_file(const char *action, IsimudString *path, const char *mode) {
    static int64_t next_id = FIRST_FILE_ID;
    const char *reason = NULL;
    FILE *file = open_file(path, mode, &reason);
    if (file == NULL) {
        fail_with_file(action, path, reason);
        return 0;
    }
    isimud_rt_string_release(path);
    LOCK(files_mutex);
    if (open_count == open_room) {
        size_t room = open_room == 0 ? 8 : open_room * 2;
        ProgramFile *larger = realloc(open_files, room * sizeof *larger);
        if (larger == NULL) {
            static const char message[] = "out of memory";
            isimud_rt_panic(message, sizeof message - 1);
        }
        open_files = larger;
        open_room = room;
    }
    int64_t id = next_id++;
    open_files[open_count++] = (ProgramFile){id, file, 0, 0};
    UNLOCK(files_mutex);
    return id;
}

int64_t isimud_rt_io_open(IsimudString *path) {
    return add_file("cannot open ", path, "rb");
}

int64_t isimud_rt_io_create(IsimudString *path) {
    return add_file("cannot create ", path, "wb");
}

int64_t isimud_rt_io_append(IsimudString *path) {
    return add_file("cannot open ", path, "ab");
}

/* Where an open file is among the others, or NULL. */
static ProgramFile *find_file(int64_t id) {
    for (size_t i = open_count; i > 0; i--) {
        if (open_files[i - 1].id == id) {
            return &open_files[i - 1];
        }
    }
    return NULL;
}

static void fail_as_closed(int64_t id) {
    failure = text_of(id < FIRST_FILE_ID ? "this file cannot do that" : "the file is closed");
}

/* An open file to read or write, which stays open until `end_use`. Fails if it was closed. */
static FILE *begin_use(int64_t id) {
    LOCK(files_mutex);
    ProgramFile *open = find_file(id);
    FILE *file = open != NULL && !open->is_closed ? open->file : NULL;
    if (file != NULL) {
        open->users++;
    }
    UNLOCK(files_mutex);
    if (file == NULL) {
        fail_as_closed(id);
    }
    return file;
}

static void end_use(int64_t id) {
    LOCK(files_mutex);
    ProgramFile *open = find_file(id);
    FILE *file = NULL;
    if (--open->users == 0 && open->is_closed) {
        file = open->file;
        *open = open_files[--open_count];
    }
    UNLOCK(files_mutex);
    if (file != NULL) {
        fclose(file);
    }
}

/* Fails with `cannot read the file: reason`. */
static void fail_with_open_file(const char *action) {
    const char *reason = strerror(errno);
    failure = isimud_rt_string_append(text_of(action), text_of(reason));
}

/* From the input, at most until the end of a line, so that it does not wait for more. */
int64_t isimud_rt_io_read(int64_t id, char *into, int64_t room) {
    if (id == STDIN_ID) {
        fflush(stdout);
        int64_t count = 0;
        int byte = 0;
        LOCK(input_mutex);
        while (count < room && byte != '\n' && (byte = next_byte()) != EOF) {
            into[count++] = (char)byte;
        }
        UNLOCK(input_mutex);
        if (count == 0 && ferror(stdin)) {
            failure = text_of("cannot read the input");
        }
        return count;
    }
    FILE *file = begin_use(id);
    if (file == NULL) {
        return 0;
    }
    size_t count = fread(into, 1, (size_t)room, file);
    if (count == 0 && ferror(file)) {
        fail_with_open_file("cannot read the file: ");
        clearerr(file);
    }
    end_use(id);
    return (int64_t)count;
}

void isimud_rt_io_write(int64_t id, const char *from, int64_t length) {
    if (id == STDOUT_ID) {
        fwrite(from, 1, (size_t)length, stdout);
        isimud_rt_show();
        return;
    }
    FILE *file = begin_use(id);
    if (file == NULL) {
        return;
    }
    if (fwrite(from, 1, (size_t)length, file) != (size_t)length) {
        fail_with_open_file("cannot write the file: ");
        clearerr(file);
    }
    end_use(id);
}

void isimud_rt_io_close(int64_t id) {
    LOCK(files_mutex);
    ProgramFile *open = find_file(id);
    _Bool is_open = open != NULL && !open->is_closed;
    FILE *file = NULL;
    if (is_open && open->users > 0) {
        open->is_closed = 1;
    } else if (is_open) {
        file = open->file;
        *open = open_files[--open_count];
    }
    UNLOCK(files_mutex);
    if (!is_open) {
        fail_as_closed(id);
    }
    /* A full disk may be noticed only here. */
    if (file != NULL && fclose(file) != 0) {
        fail_with_open_file("cannot write the file: ");
    }
}

void isimud_rt_io_delete_file(IsimudString *path) {
    const char *reason = NULL;
    PathCharacter *name = system_path(path, "", &reason);
    if (name != NULL) {
#ifdef _WIN32
        int result = _wunlink(name);
#else
        int result = unlink(name);
#endif
        if (result != 0) {
            reason = strerror(errno);
        }
        free(name);
    }
    if (reason != NULL) {
        fail_with_file("cannot delete ", path, reason);
        return;
    }
    isimud_rt_string_release(path);
}

/* Adds a name that the system gave to a list, unless it stands for the folder itself or the
 * one around it. */
static IsimudList *add_name(IsimudList *names, const char *name, const char **reason) {
    int64_t length = (int64_t)strlen(name);
    if (strcmp(name, ".") == 0 || strcmp(name, "..") == 0) {
        return names;
    }
    if (!is_utf8(name, length)) {
        *reason = "it has a name that is not UTF-8 text";
        return names;
    }
    return add_text(names, name, name + length);
}

static int compare_names(const void *a, const void *b) {
    const IsimudString *first = *(IsimudString *const *)a;
    const IsimudString *second = *(IsimudString *const *)b;
    int64_t shorter = first->length < second->length ? first->length : second->length;
    int order = memcmp(first->bytes, second->bytes, (size_t)shorter);
    return order != 0 ? order : (first->length > second->length) - (first->length < second->length);
}

IsimudList *isimud_rt_io_list_folder(IsimudString *path) {
    const char *reason = NULL;
    IsimudList *names = &isimud_rt_empty_list;
#ifdef _WIN32
    /* With an ending alone, an empty path would be the root of the disk. */
    PathCharacter *pattern = NULL;
    if (path->length == 0) {
        reason = strerror(ENOENT);
    } else {
        pattern = system_path(path, "/*", &reason);
    }
    if (pattern != NULL) {
        struct _wfinddata64_t found;
        intptr_t search = _wfindfirst64(pattern, &found);
        if (search == -1) {
            reason = strerror(errno);
        } else {
            do {
                /* Each unit of UTF-16 takes up to 3 bytes. */
                char name[sizeof found.name / sizeof *found.name * 3];
                int count = WideCharToMultiByte(CP_UTF8, WC_ERR_INVALID_CHARS, found.name, -1,
                                                name, sizeof name, NULL, NULL);
                names = add_name(names, count > 0 ? name : "\xff", &reason);
            } while (reason == NULL && _wfindnext64(search, &found) == 0);
            if (reason == NULL && errno != ENOENT) {
                reason = strerror(errno);
            }
            _findclose(search);
        }
        free(pattern);
    }
#else
    PathCharacter *name = system_path(path, "", &reason);
    if (name != NULL) {
        DIR *folder = opendir(name);
        if (folder == NULL) {
            reason = strerror(errno);
        } else {
            struct dirent *entry;
            while (reason == NULL && (errno = 0, entry = readdir(folder)) != NULL) {
                names = add_name(names, entry->d_name, &reason);
            }
            if (reason == NULL && errno != 0) {
                reason = strerror(errno);
            }
            closedir(folder);
        }
        free(name);
    }
#endif
    if (reason != NULL) {
        isimud_rt_list_release(names);
        fail_with_file("cannot list ", path, reason);
        return NULL;
    }
    /* Each system gives them in an order of its own. */
    if (names->length > 1) {
        qsort(element_at(names, 0), (size_t)names->length, sizeof(IsimudString *), compare_names);
    }
    isimud_rt_string_release(path);
    return names;
}

/* The rest of `std.io`: folders, and what is known about files. */

#ifdef _WIN32
typedef struct _stat64 FileStatus;

/* The reason why a function of Windows failed, in the words of the C library. */
static const char *system_reason(void) {
    switch (GetLastError()) {
    case ERROR_FILE_NOT_FOUND:
    case ERROR_PATH_NOT_FOUND:
    case ERROR_INVALID_NAME:
    case ERROR_DIRECTORY:
        return strerror(ENOENT);
    case ERROR_ACCESS_DENIED:
    case ERROR_SHARING_VIOLATION:
        return strerror(EACCES);
    case ERROR_FILE_EXISTS:
    case ERROR_ALREADY_EXISTS:
        return strerror(EEXIST);
    case ERROR_NOT_SAME_DEVICE:
        return strerror(EXDEV);
    case ERROR_BAD_EXE_FORMAT:
        return strerror(ENOEXEC);
    case ERROR_DISK_FULL:
        return strerror(ENOSPC);
    case ERROR_NOT_ENOUGH_MEMORY:
        return strerror(ENOMEM);
    default:
        return strerror(EIO);
    }
}

static int read_status(const PathCharacter *name, FileStatus *status) {
    return _wstat64(name, status);
}
#define IS_FOLDER(status) (((status).st_mode & _S_IFMT) == _S_IFDIR)
#define IS_FILE(status) (((status).st_mode & _S_IFMT) == _S_IFREG)
#else
typedef struct stat FileStatus;

static int read_status(const PathCharacter *name, FileStatus *status) {
    return stat(name, status);
}
#define IS_FOLDER(status) S_ISDIR((status).st_mode)
#define IS_FILE(status) S_ISREG((status).st_mode)
#endif

/* What a path leads to. Takes it over if that fails, with the reason. */
static _Bool status_of(IsimudString *path, FileStatus *status) {
    const char *reason = NULL;
    PathCharacter *name = system_path(path, "", &reason);
    if (name != NULL && read_status(name, status) != 0) {
        reason = strerror(errno);
    }
    free(name);
    if (reason != NULL) {
        fail_with_file("cannot read ", path, reason);
        return 0;
    }
    return 1;
}

int64_t isimud_rt_io_kind(IsimudString *path) {
    const char *reason;
    FileStatus status;
    int64_t kind = 0;
    PathCharacter *name = system_path(path, "", &reason);
    if (name != NULL && read_status(name, &status) == 0) {
        kind = IS_FILE(status) ? 1 : IS_FOLDER(status) ? 2 : 3;
    }
    free(name);
    isimud_rt_string_release(path);
    return kind;
}

_Bool isimud_rt_io_is_link(IsimudString *path) {
    const char *reason;
    _Bool is_link = 0;
    PathCharacter *name = system_path(path, "", &reason);
    if (name != NULL) {
#ifdef _WIN32
        /* Also a folder that stands for another, which Windows calls a junction. */
        DWORD attributes = GetFileAttributesW(name);
        is_link = attributes != INVALID_FILE_ATTRIBUTES &&
                  (attributes & FILE_ATTRIBUTE_REPARSE_POINT) != 0;
#else
        struct stat status;
        is_link = lstat(name, &status) == 0 && S_ISLNK(status.st_mode);
#endif
    }
    free(name);
    isimud_rt_string_release(path);
    return is_link;
}

int64_t isimud_rt_io_file_size(IsimudString *path) {
    FileStatus status;
    if (!status_of(path, &status)) {
        return 0;
    }
    if (!IS_FILE(status)) {
        fail_with_file("cannot read ", path, "it is not a file");
        return 0;
    }
    isimud_rt_string_release(path);
    return (int64_t)status.st_size;
}

double isimud_rt_io_modified(IsimudString *path) {
    FileStatus status;
    if (!status_of(path, &status)) {
        return 0;
    }
    isimud_rt_string_release(path);
#ifdef _WIN32
    return (double)status.st_mtime;
#elif defined(__APPLE__)
    return (double)status.st_mtimespec.tv_sec + (double)status.st_mtimespec.tv_nsec / 1e9;
#else
    return (double)status.st_mtim.tv_sec + (double)status.st_mtim.tv_nsec / 1e9;
#endif
}

void isimud_rt_io_make_folder(IsimudString *path) {
    const char *reason = NULL;
    PathCharacter *name = system_path(path, "", &reason);
    if (name != NULL) {
#ifdef _WIN32
        int result = _wmkdir(name);
#else
        int result = mkdir(name, 0777);
#endif
        int problem = errno;
        FileStatus status;
        /* Something else may have created it just now. */
        if (result != 0 && !(problem == EEXIST && read_status(name, &status) == 0 &&
                             IS_FOLDER(status))) {
            reason = strerror(problem);
        }
        free(name);
    }
    if (reason != NULL) {
        fail_with_file("cannot create ", path, reason);
        return;
    }
    isimud_rt_string_release(path);
}

/* Deletes an empty folder, or a link. */
static void remove_entry(IsimudString *path, _Bool is_link) {
    const char *reason = NULL;
    PathCharacter *name = system_path(path, "", &reason);
    if (name != NULL) {
#ifdef _WIN32
        /* A link to a folder is deleted like a folder. */
        DWORD attributes = GetFileAttributesW(name);
        _Bool is_folder = attributes != INVALID_FILE_ATTRIBUTES &&
                          (attributes & FILE_ATTRIBUTE_DIRECTORY) != 0;
        int result = is_link && !is_folder ? _wunlink(name) : _wrmdir(name);
#else
        int result = is_link ? unlink(name) : rmdir(name);
#endif
        if (result != 0) {
            reason = strerror(errno);
        }
        free(name);
    }
    if (reason != NULL) {
        fail_with_file("cannot delete ", path, reason);
        return;
    }
    isimud_rt_string_release(path);
}

void isimud_rt_io_remove_folder(IsimudString *path) {
    remove_entry(path, 0);
}

void isimud_rt_io_remove_link(IsimudString *path) {
    remove_entry(path, 1);
}

void isimud_rt_io_rename(IsimudString *from, IsimudString *to) {
    const char *reason = NULL;
    PathCharacter *old = system_path(from, "", &reason);
    PathCharacter *new = system_path(to, "", &reason);
    if (old != NULL && new != NULL) {
#ifdef _WIN32
        if (!MoveFileExW(old, new, MOVEFILE_REPLACE_EXISTING)) {
            reason = system_reason();
        }
#else
        if (rename(old, new) != 0) {
            reason = strerror(errno);
        }
#endif
    }
    free(old);
    free(new);
    isimud_rt_string_release(to);
    if (reason != NULL) {
        fail_with_file("cannot rename ", from, reason);
        return;
    }
    isimud_rt_string_release(from);
}

/* Returns the reason why it failed, or NULL. */
static const char *copy_bytes(const PathCharacter *from, const PathCharacter *to) {
#ifdef _WIN32
    return CopyFileW(from, to, FALSE) ? NULL : system_reason();
#else
    const char *reason = NULL;
    struct stat source, target;
    int input = open(from, O_RDONLY | O_CLOEXEC);
    if (input < 0 || fstat(input, &source) != 0) {
        reason = strerror(errno);
    } else if (S_ISDIR(source.st_mode)) {
        reason = strerror(EISDIR);
    } else if (stat(to, &target) == 0 && source.st_dev == target.st_dev &&
               source.st_ino == target.st_ino) {
        /* Opening it to write would empty it. */
        reason = "both paths are the same file";
    }
    int output = -1;
    if (reason == NULL) {
        output = open(to, O_WRONLY | O_CREAT | O_TRUNC | O_CLOEXEC, source.st_mode & 0777);
        reason = output < 0 ? strerror(errno) : NULL;
    }
    static const size_t size = 1 << 16;
    char *bytes = reason == NULL ? malloc(size) : NULL;
    if (reason == NULL && bytes == NULL) {
        reason = strerror(ENOMEM);
    }
    while (reason == NULL) {
        ssize_t count = read(input, bytes, size);
        if (count == 0) {
            break;
        }
        for (ssize_t done = 0; done < count && reason == NULL;) {
            ssize_t written = write(output, bytes + done, (size_t)(count - done));
            if (written >= 0) {
                done += written;
            } else if (errno != EINTR) {
                reason = strerror(errno);
            }
        }
        if (count < 0 && errno != EINTR) {
            reason = strerror(errno);
        }
    }
    free(bytes);
    if (input >= 0) {
        close(input);
    }
    /* A full disk may be noticed only here. */
    if (output >= 0 && close(output) != 0 && reason == NULL) {
        reason = strerror(errno);
    }
    return reason;
#endif
}

void isimud_rt_io_copy_file(IsimudString *from, IsimudString *to) {
    const char *reason = NULL;
    PathCharacter *source = system_path(from, "", &reason);
    PathCharacter *target = system_path(to, "", &reason);
    if (source != NULL && target != NULL) {
        reason = copy_bytes(source, target);
    }
    free(source);
    free(target);
    isimud_rt_string_release(to);
    if (reason != NULL) {
        fail_with_file("cannot copy ", from, reason);
        return;
    }
    isimud_rt_string_release(from);
}

/* The functions of `std.path`, declared in library/std/path.imud. */

static IsimudString *part_of(IsimudString *text, const char *start, const char *end);

#ifdef _WIN32
/* The text of a path of the system, which it frees. NULL if there is none. */
static IsimudString *text_of_path(wchar_t *name) {
    IsimudString *path = NULL;
    int size = name == NULL ? 0
                            : WideCharToMultiByte(CP_UTF8, WC_ERR_INVALID_CHARS, name, -1, NULL, 0,
                                                  NULL, NULL);
    char *text = size > 0 ? malloc((size_t)size) : NULL;
    if (text != NULL) {
        WideCharToMultiByte(CP_UTF8, 0, name, -1, text, size, NULL, NULL);
        for (char *at = text; *at != 0; at++) {
            *at = *at == '\\' ? '/' : *at;
        }
        path = text_of(text);
    }
    free(text);
    free(name);
    return path;
}
#endif

/* The whole path of one that has a root and still depends on the current folder, as `C:song.mp3`
 * and `/song.mp3` do on Windows. */
IsimudString *isimud_rt_path_full(IsimudString *path) {
#ifdef _WIN32
    const char *reason = "it is not valid";
    wchar_t *name = system_path(path, "", &reason);
    IsimudString *full = text_of_path(name == NULL ? NULL : _wfullpath(NULL, name, 0));
    free(name);
    if (full == NULL) {
        fail_with_file("cannot find the whole path of ", path, reason);
        return NULL;
    }
    isimud_rt_string_release(path);
    return full;
#else
    return path;
#endif
}

IsimudString *isimud_rt_path_current(void) {
    IsimudString *path = NULL;
#ifdef _WIN32
    path = text_of_path(_wgetcwd(NULL, 0));
#else
    char *name = getcwd(NULL, 0);
    if (name != NULL && is_utf8(name, (int64_t)strlen(name))) {
        path = text_of(name);
    }
    free(name);
#endif
    if (path == NULL) {
        failure = text_of("cannot read the path of the current folder");
    }
    return path;
}

IsimudString *isimud_rt_io_current_folder(void) {
    return isimud_rt_path_current();
}

_Bool isimud_rt_path_has_disks(void) {
#ifdef _WIN32
    return 1;
#else
    return 0;
#endif
}

static _Bool separates(char byte) {
#ifdef _WIN32
    return byte == '/' || byte == '\\';
#else
    return byte == '/';
#endif
}

static int64_t root_of(const IsimudString *path) {
    int64_t at = 0;
#ifdef _WIN32
    if (path->length >= 2 && path->bytes[1] == ':') {
        at = 2;
    }
#endif
    while (at < path->length && separates(path->bytes[at])) {
        at++;
    }
    return at;
}

static int64_t end_of_name(const IsimudString *path) {
    int64_t root = root_of(path);
    int64_t end = path->length;
    while (end > root && separates(path->bytes[end - 1])) {
        end--;
    }
    return end;
}

static int64_t start_of_name(const IsimudString *path) {
    int64_t root = root_of(path);
    int64_t start = end_of_name(path);
    while (start > root && !separates(path->bytes[start - 1])) {
        start--;
    }
    return start;
}

int64_t isimud_rt_path_root_length(IsimudString *path) {
    int64_t length = root_of(path);
    isimud_rt_string_release(path);
    return length;
}

int64_t isimud_rt_path_name_start(IsimudString *path) {
    int64_t start = start_of_name(path);
    isimud_rt_string_release(path);
    return start;
}

int64_t isimud_rt_path_name_end(IsimudString *path) {
    int64_t end = end_of_name(path);
    isimud_rt_string_release(path);
    return end;
}

/* The bytes from `start` to `end`. If `start` is -1, those before `end` without separators at
 * their end, apart from the root. */
IsimudString *isimud_rt_path_part(IsimudString *path, int64_t start, int64_t end) {
    if (start < 0) {
        int64_t root = root_of(path);
        start = 0;
        while (end > root && separates(path->bytes[end - 1])) {
            end--;
        }
    }
    return part_of(path, path->bytes + start, path->bytes + end);
}

/* The functions of `std.process`, declared in library/std/process.imud. A program reads its input from a
 * file without a name and writes to two others. With pipes, both programs could wait for each
 * other forever. */

#ifdef _WIN32
typedef HANDLE ProcessId;
typedef HANDLE Stream;
#define NO_STREAM NULL
#else
typedef pid_t ProcessId;
typedef int Stream;
#define NO_STREAM (-1)
extern char **environ;
#endif

typedef struct {
    int64_t id;
    ProcessId process;
    /* Its output and its errors, if they are kept. */
    Stream streams[2];
    int64_t code;
    _Bool has_ended;
} ProgramProcess;

static ProgramProcess *processes = NULL;
static size_t process_count = 0;
static size_t process_room = 0;

static ProgramProcess *find_process(int64_t id) {
    for (size_t i = 0; i < process_count; i++) {
        if (processes[i].id == id) {
            return &processes[i];
        }
    }
    return NULL;
}

static void close_stream(Stream stream) {
    if (stream != NO_STREAM) {
#ifdef _WIN32
        CloseHandle(stream);
#else
        close(stream);
#endif
    }
}

/* A file that is gone once it is closed. */
static Stream new_stream(void) {
#ifdef _WIN32
    wchar_t folder[MAX_PATH + 1], name[MAX_PATH + 1];
    if (GetTempPathW(MAX_PATH + 1, folder) == 0 || GetTempFileNameW(folder, L"ain", 0, name) == 0) {
        return NO_STREAM;
    }
    HANDLE file = CreateFileW(name, GENERIC_READ | GENERIC_WRITE | DELETE,
                              FILE_SHARE_READ | FILE_SHARE_WRITE | FILE_SHARE_DELETE, NULL,
                              CREATE_ALWAYS, FILE_ATTRIBUTE_TEMPORARY | FILE_FLAG_DELETE_ON_CLOSE,
                              NULL);
    return file == INVALID_HANDLE_VALUE ? NO_STREAM : file;
#else
    FILE *file = tmpfile();
    if (file == NULL) {
        return NO_STREAM;
    }
    int copy = fcntl(fileno(file), F_DUPFD_CLOEXEC, 3);
    fclose(file);
    return copy;
#endif
}

/* Writes the text and goes back to its start. */
static _Bool fill_stream(Stream stream, const IsimudString *text) {
    int64_t done = 0;
    while (done < text->length) {
        int64_t rest = text->length - done;
        size_t most = rest < 1 << 30 ? (size_t)rest : (size_t)1 << 30;
#ifdef _WIN32
        DWORD count = 0;
        if (!WriteFile(stream, text->bytes + done, (DWORD)most, &count, NULL)) {
            return 0;
        }
#else
        ssize_t count = write(stream, text->bytes + done, most);
        if (count < 0) {
            if (errno == EINTR) {
                continue;
            }
            return 0;
        }
#endif
        done += (int64_t)count;
    }
#ifdef _WIN32
    LARGE_INTEGER start = {.QuadPart = 0};
    return SetFilePointerEx(stream, start, NULL, FILE_BEGIN) != 0;
#else
    return lseek(stream, 0, SEEK_SET) == 0;
#endif
}

/* All that was written to a stream, or NULL. */
static IsimudString *drain_stream(Stream stream) {
#ifdef _WIN32
    LARGE_INTEGER start = {.QuadPart = 0};
    if (!SetFilePointerEx(stream, start, NULL, FILE_BEGIN)) {
        return NULL;
    }
#else
    if (lseek(stream, 0, SEEK_SET) != 0) {
        return NULL;
    }
#endif
    IsimudString *text = new_string("", 0, 4096);
    for (;;) {
        text = grow(text);
        int64_t room = room_of(text) - text->length;
        size_t most = room < 1 << 30 ? (size_t)room : (size_t)1 << 30;
#ifdef _WIN32
        DWORD count = 0;
        if (!ReadFile(stream, text->bytes + text->length, (DWORD)most, &count, NULL)) {
#else
        ssize_t count = read(stream, text->bytes + text->length, most);
        if (count < 0) {
            if (errno == EINTR) {
                continue;
            }
#endif
            isimud_rt_string_release(text);
            return NULL;
        }
        if (count == 0) {
            return text;
        }
        text->length += (int64_t)count;
    }
}

#ifdef _WIN32
/* Adds an argument so that the program finds it as it is: Windows gives a program one text, which
 * the program takes apart by the rules of its C library. */
static wchar_t *add_argument(wchar_t *to, const wchar_t *from) {
    *to++ = L'"';
    size_t slashes = 0;
    for (; *from != 0; from++) {
        if (*from == L'"') {
            /* Twice the slashes before it, and one for the quote. */
            for (size_t i = 0; i <= slashes; i++) {
                *to++ = L'\\';
            }
        }
        slashes = *from == L'\\' ? slashes + 1 : 0;
        *to++ = *from;
    }
    for (size_t i = 0; i < slashes; i++) {
        *to++ = L'\\';
    }
    *to++ = L'"';
    return to;
}

/* `cmd` reads the arguments of its scripts by other rules, with which a text could start more. */
static _Bool is_script(const IsimudString *program) {
    int64_t end = program->length;
    while (end > 0 && (program->bytes[end - 1] == ' ' || program->bytes[end - 1] == '.')) {
        end--;
    }
    return end >= 4 && (_strnicmp(program->bytes + end - 4, ".bat", 4) == 0 ||
                        _strnicmp(program->bytes + end - 4, ".cmd", 4) == 0);
}
#endif

#ifdef _WIN32
/* How `cmd` gets a command: between quotes that it takes away, with the rest as it is. Its place
 * is that of the system, as a `cmd.exe` in this folder would come first. For `free`. */
static wchar_t *shell_line(const wchar_t *command) {
    wchar_t folder[MAX_PATH];
    UINT length = GetSystemDirectoryW(folder, MAX_PATH);
    size_t size = MAX_PATH + wcslen(command) + 32;
    wchar_t *line = length == 0 || length >= MAX_PATH ? NULL : malloc(size * sizeof *line);
    if (line != NULL) {
        wcscpy(line, L"\"");
        wcscat(line, folder);
        wcscat(line, L"\\cmd.exe\" /d /s /c \"");
        wcscat(line, command);
        wcscat(line, L"\"");
    }
    return line;
}
#endif

/* Starts a program, or the command `names[0]` in a shell. Without streams it has those of this
 * one. Two `others` are files 3 and 4 there, only on Windows. Returns the reason if it failed. */
static const char *spawn(PathCharacter **names, int64_t count, _Bool is_shell,
                         const PathCharacter *folder, const Stream *streams, const Stream *others,
                         ProcessId *process) {
#ifdef _WIN32
    size_t size = 1;
    for (int64_t i = 0; i < count; i++) {
        size += wcslen(names[i]) * 2 + 3;
    }
    wchar_t *line = is_shell ? shell_line(names[0]) : malloc(size * sizeof *line);
    if (line == NULL) {
        return strerror(ENOMEM);
    }
    wchar_t *end = line;
    for (int64_t i = 0; i < count && !is_shell; i++) {
        if (i > 0) {
            *end++ = L' ';
        }
        end = add_argument(end, names[i]);
    }
    if (!is_shell) {
        *end = 0;
    }
    STARTUPINFOW start = {.cb = sizeof start, .dwFlags = STARTF_USESTDHANDLES};
    start.hStdInput = streams != NULL ? streams[0] : GetStdHandle(STD_INPUT_HANDLE);
    start.hStdOutput = streams != NULL ? streams[1] : GetStdHandle(STD_OUTPUT_HANDLE);
    start.hStdError = streams != NULL ? streams[2] : GetStdHandle(STD_ERROR_HANDLE);
    for (int i = 0; streams != NULL && i < 3; i++) {
        SetHandleInformation(streams[i], HANDLE_FLAG_INHERIT, HANDLE_FLAG_INHERIT);
    }
    /* What the C library of Windows passes on to the one of the other program: a count, what each
     * file is, and their handles. Files that are not open here are those above. */
    enum { OPEN = 1, PIPE = 8, FILES = 5 };
    BYTE files[sizeof(int) + FILES * (1 + sizeof(HANDLE))] = {0};
    if (others != NULL) {
        HANDLE handles[FILES] = {INVALID_HANDLE_VALUE, INVALID_HANDLE_VALUE, INVALID_HANDLE_VALUE,
                                 others[0], others[1]};
        files[0] = FILES;
        files[sizeof(int) + 3] = files[sizeof(int) + 4] = OPEN | PIPE;
        memcpy(files + sizeof(int) + FILES, handles, sizeof handles);
        start.cbReserved2 = sizeof files;
        start.lpReserved2 = files;
    }
    PROCESS_INFORMATION started;
    _Bool is_started = CreateProcessW(NULL, line, NULL, NULL, TRUE, 0, NULL, folder, &start,
                                      &started) != 0;
    const char *reason = is_started ? NULL : system_reason();
    for (int i = 0; streams != NULL && i < 3; i++) {
        SetHandleInformation(streams[i], HANDLE_FLAG_INHERIT, 0);
    }
    free(line);
    if (is_started) {
        CloseHandle(started.hThread);
        *process = started.hProcess;
    }
    return reason;
#else
    (void)count;
    (void)others;
    static char shell[] = "/bin/sh", option[] = "-c";
    char *in_shell[] = {shell, option, names[0], NULL};
    char **words = is_shell ? in_shell : names;
    posix_spawn_file_actions_t actions;
    int problem = posix_spawn_file_actions_init(&actions);
    if (problem != 0) {
        return strerror(problem);
    }
    for (int i = 0; streams != NULL && i < 3 && problem == 0; i++) {
        problem = posix_spawn_file_actions_adddup2(&actions, streams[i], i);
    }
    if (folder != NULL && problem == 0) {
        problem = posix_spawn_file_actions_addchdir_np(&actions, folder);
    }
    if (problem == 0) {
        LOCK(variables_mutex);
        problem = posix_spawnp(process, words[0], &actions, NULL, words, environ);
        UNLOCK(variables_mutex);
    }
    posix_spawn_file_actions_destroy(&actions);
    return problem == 0 ? NULL : strerror(problem);
#endif
}

/* Looks whether a program ended and notes its code. The table is locked. */
static void check_process(ProgramProcess *known) {
    if (known->has_ended) {
        return;
    }
#ifdef _WIN32
    DWORD code = 0;
    if (WaitForSingleObject(known->process, 0) == WAIT_OBJECT_0) {
        GetExitCodeProcess(known->process, &code);
        CloseHandle(known->process);
        known->code = (int64_t)code;
        known->has_ended = 1;
    }
#else
    int status = 0;
    pid_t found = waitpid(known->process, &status, WNOHANG);
    if (found == known->process) {
        known->code = WIFSIGNALED(status) ? 128 + WTERMSIG(status) : WEXITSTATUS(status);
        known->has_ended = 1;
    } else if (found < 0 && errno == ECHILD) {
        /* Something else asked the system for it. */
        known->code = 255;
        known->has_ended = 1;
    }
#endif
}

static int64_t begin_program(IsimudString *program, IsimudList *args, IsimudString *input,
                             IsimudString *folder, _Bool is_kept, _Bool is_shell) {
    static int64_t next_id = 1;
    const char *reason = NULL;
    int64_t count = args->length + 1;
    int64_t id = 0;
    Stream streams[3] = {NO_STREAM, NO_STREAM, NO_STREAM};
    ProcessId process;
    PathCharacter *place = folder->length > 0 ? system_path(folder, "", &reason) : NULL;
    PathCharacter **names = calloc((size_t)count + 1, sizeof *names);
    if (names == NULL) {
        reason = strerror(ENOMEM);
    }
    for (int64_t i = 0; i < count && reason == NULL; i++) {
        IsimudString *text = i == 0 ? program : *(IsimudString **)(void *)element_at(args, i - 1);
        if (memchr(text->bytes, 0, (size_t)text->length) != NULL) {
            reason = "an argument cannot contain a zero byte";
        } else {
            names[i] = system_path(text, "", &reason);
        }
    }
    if (reason == NULL && !is_shell && program->length == 0) {
        reason = strerror(ENOENT);
    }
#ifdef _WIN32
    if (reason != NULL || is_shell) {
        /* The shell reads its command by its own rules. */
    } else if (is_script(program)) {
        reason = "scripts of `cmd` do not take arguments safely; start `cmd` with them";
    } else if (memchr(program->bytes, '"', (size_t)program->length) != NULL) {
        reason = strerror(ENOENT);
    }
#endif
    for (int i = 0; is_kept && i < 3 && reason == NULL; i++) {
        streams[i] = new_stream();
        if (streams[i] == NO_STREAM || (i == 0 && !fill_stream(streams[0], input))) {
            reason = "no temporary file can be written";
        }
    }
    if (reason == NULL) {
        /* What this program wrote comes before what the other writes. */
        fflush(stdout);
        LOCK(files_mutex);
        if (process_count == process_room) {
            size_t room = process_room == 0 ? 8 : process_room * 2;
            ProgramProcess *larger = realloc(processes, room * sizeof *larger);
            if (larger == NULL) {
                reason = strerror(ENOMEM);
            } else {
                processes = larger;
                process_room = room;
            }
        }
        /* The system keeps those that ended until someone asks for their code, and nobody may
         * wait for them. */
        for (size_t i = 0; i < process_count; i++) {
            check_process(&processes[i]);
        }
        if (reason == NULL) {
            reason = spawn(names, count, is_shell, place, is_kept ? streams : NULL, NULL, &process);
        }
        if (reason == NULL) {
            id = next_id++;
            processes[process_count++] =
                (ProgramProcess){id, process, {streams[1], streams[2]}, 0, 0};
        }
        UNLOCK(files_mutex);
    }
    close_stream(streams[0]);
    if (reason != NULL) {
        close_stream(streams[1]);
        close_stream(streams[2]);
    }
    for (int64_t i = 0; names != NULL && i < count; i++) {
        free(names[i]);
    }
    free(names);
    free(place);
    isimud_rt_list_release(args);
    isimud_rt_string_release(input);
    isimud_rt_string_release(folder);
    if (reason != NULL) {
        fail_with_file("cannot start ", program, reason);
        return 0;
    }
    isimud_rt_string_release(program);
    return id;
}

int64_t isimud_rt_process_begin(IsimudString *program, IsimudList *args, IsimudString *input,
                              IsimudString *folder, _Bool is_kept) {
    return begin_program(program, args, input, folder, is_kept, 0);
}

int64_t isimud_rt_process_begin_shell(IsimudString *command, IsimudString *input, IsimudString *folder) {
    return begin_program(command, &isimud_rt_empty_list, input, folder, 1, 1);
}

int64_t isimud_rt_process_await_end(int64_t id) {
    for (;;) {
        LOCK(files_mutex);
        ProgramProcess *known = find_process(id);
        if (known == NULL) {
            UNLOCK(files_mutex);
            failure = text_of("there is no such program");
            return 0;
        }
        check_process(known);
        _Bool has_ended = known->has_ended;
        int64_t code = known->code;
        ProcessId process = known->process;
#ifdef _WIN32
        /* Another thread may close the one in the table meanwhile. */
        HANDLE copy = NULL;
        if (!has_ended) {
            DuplicateHandle(GetCurrentProcess(), process, GetCurrentProcess(), &copy, SYNCHRONIZE,
                            FALSE, 0);
        }
#endif
        UNLOCK(files_mutex);
        if (has_ended) {
            return code;
        }
#ifdef _WIN32
        WaitForSingleObject(copy, INFINITE);
        CloseHandle(copy);
#else
        /* Leaves the end of the program to `check_process`, which one thread at a time calls. */
        siginfo_t ended;
        (void)waitid(P_PID, (id_t)process, &ended, WEXITED | WNOWAIT);
#endif
    }
}

_Bool isimud_rt_process_is_alive(int64_t id) {
    LOCK(files_mutex);
    ProgramProcess *known = find_process(id);
    if (known != NULL) {
        check_process(known);
    }
    _Bool is_alive = known != NULL && !known->has_ended;
    UNLOCK(files_mutex);
    return is_alive;
}

void isimud_rt_process_end(int64_t id) {
    LOCK(files_mutex);
    ProgramProcess *known = find_process(id);
    if (known != NULL) {
        check_process(known);
        if (!known->has_ended) {
#ifdef _WIN32
            TerminateProcess(known->process, 137);
#else
            kill(known->process, SIGKILL);
#endif
        }
    }
    UNLOCK(files_mutex);
}

IsimudString *isimud_rt_process_take(int64_t id, int64_t stream) {
    LOCK(files_mutex);
    ProgramProcess *known = find_process(id);
    Stream from = known->streams[stream - 1];
    known->streams[stream - 1] = NO_STREAM;
    UNLOCK(files_mutex);
    IsimudString *text = drain_stream(from);
    close_stream(from);
    if (text == NULL) {
        failure = text_of("cannot read what the program wrote");
        return NULL;
    }
#ifdef _WIN32
    if (!is_utf8(text->bytes, text->length) && text->length < INT32_MAX / 4) {
        /* Older programs write in the code page of the console. */
        int size = MultiByteToWideChar(CP_OEMCP, 0, text->bytes, (int)text->length, NULL, 0);
        wchar_t *wide_text = malloc((size_t)size * sizeof *wide_text);
        if (wide_text != NULL) {
            MultiByteToWideChar(CP_OEMCP, 0, text->bytes, (int)text->length, wide_text, size);
            IsimudString *converted = new_string("", 0, (int64_t)size * 3);
            converted->length = WideCharToMultiByte(CP_UTF8, 0, wide_text, size, converted->bytes,
                                                    size * 3, NULL, NULL);
            isimud_rt_string_release(text);
            text = converted;
        }
        free(wide_text);
    }
#endif
    if (!is_utf8(text->bytes, text->length)) {
        isimud_rt_string_release(text);
        failure = text_of("what the program wrote is not UTF-8 text");
        return NULL;
    }
    return text;
}

void isimud_rt_process_forget(int64_t id) {
    LOCK(files_mutex);
    ProgramProcess *known = find_process(id);
    if (known != NULL) {
        close_stream(known->streams[0]);
        close_stream(known->streams[1]);
        *known = processes[--process_count];
    }
    UNLOCK(files_mutex);
}

void isimud_rt_process_exit(int64_t code) {
    if (code < 0 || code > 255) {
        static const char message[] = "the code of `exit` goes from 0 to 255";
        isimud_rt_panic(message, sizeof message - 1);
    }
    fflush(stdout);
    fflush(stderr);
#ifdef _WIN32
    restore_console();
#endif
    /* Files that are still open are written out. Other threads may use them, so nothing else of
     * the program ends. */
    fflush(NULL);
    _Exit((int)code);
}

int64_t isimud_rt_process_id(void) {
#ifdef _WIN32
    return (int64_t)GetCurrentProcessId();
#else
    return (int64_t)getpid();
#endif
}

/* The functions of `std.net`, declared in library/std/net.imud. */

double isimud_rt_time_monotonic(void);

#ifdef _WIN32
typedef SOCKET Socket;
#define NO_SOCKET INVALID_SOCKET
#define close_socket closesocket
#define MSG_NOSIGNAL 0
#define SHUT_WR SD_SEND
#define SHUT_RDWR SD_BOTH
#else
typedef int Socket;
#define NO_SOCKET (-1)
#define close_socket close
#ifndef MSG_NOSIGNAL
/* `prepare_socket` does it where there is no such flag. */
#define MSG_NOSIGNAL 0
#endif
#endif

enum { LONGEST_LINE = 1 << 20, RECEIVE_SIZE = 1 << 14 };

/* Encrypted connections. The system does the encryption: OpenSSL on Linux, which only programs
 * that ask for it load, Schannel on Windows and Secure Transport on macOS. Each one only turns
 * bytes into others, from `in` and to `out`, and the functions of `std.net` send and receive. */

typedef enum { SECURE_DONE, SECURE_WAITS, SECURE_ENDED, SECURE_FAILED } SecureResult;

typedef struct {
    char *bytes;
    size_t length, room;
} Bytes;

typedef struct Secure {
    /* What arrived and what has to be sent, both encrypted. */
    Bytes in, out;
    /* The name or address that the certificate has to be for. */
    char host[256];
    /* The certificates of the authorities to trust in place of those of the system. */
    Bytes authorities;
    _Bool is_ready;
#ifdef _WIN32
    CredHandle credentials;
    CtxtHandle context;
    _Bool has_credentials, has_context;
    SecPkgContext_StreamSizes sizes;
    /* What was decrypted and did not fit. */
    Bytes plain;
#elif defined(__APPLE__)
    SSLContextRef context;
#else
    void *ssl, *incoming, *outgoing;
#endif
#ifdef ISIMUD_RT_THREADS
    Mutex lock;
#endif
} Secure;

/* Why the last call of this thread failed. Unlike the connection, no other thread frees it. */
static PER_THREAD char secure_problem[320];

#define NOT_TRUSTED "its certificate is not from an authority that is trusted here"
#define WRONG_NAME "its certificate is for another name"
#define NOT_VALID_NOW "its certificate has expired or is not valid yet"

static void keep_bytes(Bytes *to, const char *from, size_t length) {
    if (to->room - to->length < length) {
        size_t room = (to->length + length) * 2;
        char *larger = realloc(to->bytes, room);
        if (larger == NULL) {
            static const char message[] = "out of memory";
            isimud_rt_panic(message, sizeof message - 1);
        }
        to->bytes = larger;
        to->room = room;
    }
    if (length > 0) {
        memcpy(to->bytes + to->length, from, length);
        to->length += length;
    }
}

/* Takes away the first bytes. */
static void drop_bytes(Bytes *from, size_t count) {
    from->length -= count;
    if (from->length > 0) {
        memmove(from->bytes, from->bytes + count, from->length);
    }
}

static SecureResult secure_fails(const char *problem) {
    snprintf(secure_problem, sizeof secure_problem, "%s", problem);
    return SECURE_FAILED;
}

#if defined(_WIN32) || defined(__APPLE__)
/* The next certificate between the lines of a file in the form PEM, in `into`. */
static _Bool next_certificate(const char **at, Bytes *into) {
    static const char begin[] = "-----BEGIN CERTIFICATE-----";
    static const char digits[] =
        "ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    const char *from = strstr(*at, begin);
    if (from == NULL) {
        return 0;
    }
    into->length = 0;
    uint32_t bits = 0;
    int count = 0;
    for (from += sizeof begin - 1; *from != 0 && *from != '-'; from++) {
        const char *digit = strchr(digits, *from);
        if (digit != NULL) {
            bits = bits << 6 | (uint32_t)(digit - digits);
            count += 6;
            if (count >= 8) {
                count -= 8;
                char byte = (char)(bits >> count & 255);
                keep_bytes(into, &byte, 1);
            }
        }
    }
    *at = from;
    return 1;
}
#endif

#ifdef _WIN32

static SecureResult schannel_fails(const char *action, SECURITY_STATUS status) {
    snprintf(secure_problem, sizeof secure_problem, "%s failed with the code 0x%08lx", action,
             (unsigned long)status);
    return SECURE_FAILED;
}

static SecureResult secure_start(Secure *secure) {
    DWORD flags = SCH_CRED_MANUAL_CRED_VALIDATION | SCH_CRED_NO_DEFAULT_CREDS | SCH_USE_STRONG_CRYPTO;
    /* Newer systems, which know TLS 1.3. */
    TLS_PARAMETERS without = {.grbitDisabledProtocols = SP_PROT_SSL2 | SP_PROT_SSL3 |
                                                        SP_PROT_TLS1_0 | SP_PROT_TLS1_1};
    SCH_CREDENTIALS wanted = {.dwVersion = SCH_CREDENTIALS_VERSION, .dwFlags = flags,
                              .cTlsParameters = 1, .pTlsParameters = &without};
    SECURITY_STATUS status =
        AcquireCredentialsHandleW(NULL, (wchar_t *)UNISP_NAME_W, SECPKG_CRED_OUTBOUND, NULL,
                                  &wanted, NULL, NULL, &secure->credentials, NULL);
    if (status != SEC_E_OK) {
        SCHANNEL_CRED older = {.dwVersion = SCHANNEL_CRED_VERSION, .dwFlags = flags,
                               .grbitEnabledProtocols = SP_PROT_TLS1_2_CLIENT};
        status = AcquireCredentialsHandleW(NULL, (wchar_t *)UNISP_NAME_W, SECPKG_CRED_OUTBOUND,
                                           NULL, &older, NULL, NULL, &secure->credentials, NULL);
    }
    if (status != SEC_E_OK) {
        return schannel_fails("starting the encryption", status);
    }
    secure->has_credentials = 1;
    return SECURE_DONE;
}

/* A store with the authorities that the program gave. */
static HCERTSTORE own_authorities(Secure *secure) {
    HCERTSTORE store = CertOpenStore(CERT_STORE_PROV_MEMORY, 0, 0, CERT_STORE_CREATE_NEW_FLAG, NULL);
    const char *at = secure->authorities.bytes;
    Bytes one = {0};
    while (store != NULL && next_certificate(&at, &one)) {
        CertAddEncodedCertificateToStore(store, X509_ASN_ENCODING, (BYTE *)one.bytes,
                                         (DWORD)one.length, CERT_STORE_ADD_ALWAYS, NULL);
    }
    free(one.bytes);
    return store;
}

static SecureResult check_certificate(Secure *secure) {
    PCCERT_CONTEXT found = NULL;
    SECURITY_STATUS status =
        QueryContextAttributesW(&secure->context, SECPKG_ATTR_REMOTE_CERT_CONTEXT, &found);
    if (status != SEC_E_OK || found == NULL) {
        return schannel_fails("reading its certificate", status);
    }
    HCERTSTORE store = NULL;
    HCERTCHAINENGINE engine = NULL;
    const char *problem = NULL;
    if (secure->authorities.length > 0) {
        store = own_authorities(secure);
        CERT_CHAIN_ENGINE_CONFIG config = {.cbSize = sizeof config, .hExclusiveRoot = store};
        if (store == NULL || !CertCreateCertificateChainEngine(&config, &engine)) {
            problem = NOT_TRUSTED;
        }
    }
    char *usage = (char *)szOID_PKIX_KP_SERVER_AUTH;
    CERT_CHAIN_PARA wanted = {.cbSize = sizeof wanted};
    wanted.RequestedUsage.dwType = USAGE_MATCH_TYPE_OR;
    wanted.RequestedUsage.Usage.cUsageIdentifier = 1;
    wanted.RequestedUsage.Usage.rgpszUsageIdentifier = &usage;
    PCCERT_CHAIN_CONTEXT chain = NULL;
    if (problem == NULL && !CertGetCertificateChain(engine, found, NULL, found->hCertStore, &wanted,
                                                    0, NULL, &chain)) {
        problem = NOT_TRUSTED;
    }
    if (problem == NULL) {
        wchar_t name[256];
        MultiByteToWideChar(CP_UTF8, 0, secure->host, -1, name, 256);
        SSL_EXTRA_CERT_CHAIN_POLICY_PARA server = {.dwAuthType = AUTHTYPE_SERVER,
                                                   .pwszServerName = name};
        server.cbSize = sizeof server;
        CERT_CHAIN_POLICY_PARA policy = {.cbSize = sizeof policy, .pvExtraPolicyPara = &server};
        CERT_CHAIN_POLICY_STATUS result = {.cbSize = sizeof result};
        if (!CertVerifyCertificateChainPolicy(CERT_CHAIN_POLICY_SSL, chain, &policy, &result)) {
            problem = "its certificate cannot be checked";
        } else if (result.dwError == (DWORD)CERT_E_EXPIRED) {
            problem = NOT_VALID_NOW;
        } else if (result.dwError == (DWORD)CERT_E_CN_NO_MATCH) {
            problem = WRONG_NAME;
        } else if (result.dwError == (DWORD)CERT_E_UNTRUSTEDROOT ||
                   result.dwError == (DWORD)CERT_E_CHAINING) {
            problem = NOT_TRUSTED;
        } else if (result.dwError != 0) {
            schannel_fails("checking its certificate", (SECURITY_STATUS)result.dwError);
            problem = secure_problem;
        } else if (chain->TrustStatus.dwErrorStatus &
                   (CERT_TRUST_IS_PARTIAL_CHAIN | CERT_TRUST_IS_UNTRUSTED_ROOT)) {
            /* The policy does not tell everywhere that the authority is missing. */
            problem = NOT_TRUSTED;
        } else if (chain->TrustStatus.dwErrorStatus != 0) {
            schannel_fails("checking its certificate",
                           (SECURITY_STATUS)chain->TrustStatus.dwErrorStatus);
            problem = secure_problem;
        }
    }
    if (chain != NULL) {
        CertFreeCertificateChain(chain);
    }
    if (engine != NULL) {
        CertFreeCertificateChainEngine(engine);
    }
    if (store != NULL) {
        CertCloseStore(store, 0);
    }
    CertFreeCertificateContext(found);
    if (problem == secure_problem) {
        return SECURE_FAILED;
    }
    return problem == NULL ? SECURE_DONE : secure_fails(problem);
}

static SecureResult secure_handshake(Secure *secure) {
    wchar_t name[256];
    MultiByteToWideChar(CP_UTF8, 0, secure->host, -1, name, 256);
    DWORD flags = ISC_REQ_SEQUENCE_DETECT | ISC_REQ_REPLAY_DETECT | ISC_REQ_CONFIDENTIALITY |
                  ISC_REQ_ALLOCATE_MEMORY | ISC_REQ_STREAM | ISC_REQ_MANUAL_CRED_VALIDATION |
                  ISC_REQ_USE_SUPPLIED_CREDS;
    for (;;) {
        if (secure->has_context && secure->in.length == 0) {
            return SECURE_WAITS;
        }
        SecBuffer given[2] = {{(unsigned long)secure->in.length, SECBUFFER_TOKEN, secure->in.bytes},
                              {0, SECBUFFER_EMPTY, NULL}};
        SecBuffer made[2] = {{0, SECBUFFER_TOKEN, NULL}, {0, SECBUFFER_ALERT, NULL}};
        SecBufferDesc in = {SECBUFFER_VERSION, 2, given};
        SecBufferDesc out = {SECBUFFER_VERSION, 2, made};
        DWORD got;
        SECURITY_STATUS status = InitializeSecurityContextW(
            &secure->credentials, secure->has_context ? &secure->context : NULL, name, flags, 0, 0,
            secure->has_context ? &in : NULL, 0, secure->has_context ? NULL : &secure->context,
            &out, &got, NULL);
        for (int i = 0; i < 2; i++) {
            if (made[i].pvBuffer != NULL) {
                keep_bytes(&secure->out, made[i].pvBuffer, made[i].cbBuffer);
                FreeContextBuffer(made[i].pvBuffer);
            }
        }
        if (status == SEC_E_INCOMPLETE_MESSAGE) {
            return SECURE_WAITS;
        }
        if (status == SEC_I_INCOMPLETE_CREDENTIALS) {
            /* The server would like to know who this is. The next call goes on without that. */
            continue;
        }
        if (status != SEC_E_OK && status != SEC_I_CONTINUE_NEEDED) {
            return schannel_fails("agreeing on the encryption", status);
        }
        secure->has_context = 1;
        size_t rest = given[1].BufferType == SECBUFFER_EXTRA ? given[1].cbBuffer : 0;
        drop_bytes(&secure->in, secure->in.length - rest);
        if (status == SEC_E_OK) {
            status = QueryContextAttributesW(&secure->context, SECPKG_ATTR_STREAM_SIZES,
                                             &secure->sizes);
            if (status != SEC_E_OK) {
                return schannel_fails("agreeing on the encryption", status);
            }
            return check_certificate(secure);
        }
    }
}

static SecureResult secure_read(Secure *secure, char *into, size_t room, size_t *count) {
    while (secure->plain.length == 0) {
        if (secure->in.length == 0) {
            return SECURE_WAITS;
        }
        SecBuffer parts[4] = {{(unsigned long)secure->in.length, SECBUFFER_DATA, secure->in.bytes},
                              {0, SECBUFFER_EMPTY, NULL},
                              {0, SECBUFFER_EMPTY, NULL},
                              {0, SECBUFFER_EMPTY, NULL}};
        SecBufferDesc all = {SECBUFFER_VERSION, 4, parts};
        SECURITY_STATUS status = DecryptMessage(&secure->context, &all, 0, NULL);
        if (status == SEC_E_INCOMPLETE_MESSAGE) {
            return SECURE_WAITS;
        }
        if (status == SEC_I_CONTEXT_EXPIRED) {
            return SECURE_ENDED;
        }
        if (status != SEC_E_OK && status != SEC_I_RENEGOTIATE) {
            return schannel_fails("reading what is encrypted", status);
        }
        size_t rest = 0;
        for (int i = 1; i < 4; i++) {
            if (parts[i].BufferType == SECBUFFER_DATA) {
                keep_bytes(&secure->plain, parts[i].pvBuffer, parts[i].cbBuffer);
            } else if (parts[i].BufferType == SECBUFFER_EXTRA) {
                rest = parts[i].cbBuffer;
            }
        }
        drop_bytes(&secure->in, secure->in.length - rest);
        if (status == SEC_I_RENEGOTIATE) {
            /* What TLS 1.3 sends after the start, such as a new key. */
            SecureResult result = secure->in.length == 0 ? SECURE_DONE : secure_handshake(secure);
            if (result == SECURE_WAITS) {
                return secure_fails("the other side wants to agree on the encryption again");
            }
            if (result != SECURE_DONE) {
                return result;
            }
        }
    }
    *count = secure->plain.length < room ? secure->plain.length : room;
    memcpy(into, secure->plain.bytes, *count);
    drop_bytes(&secure->plain, *count);
    return SECURE_DONE;
}

static SecureResult secure_write(Secure *secure, const char *from, size_t length) {
    size_t header = secure->sizes.cbHeader, trailer = secure->sizes.cbTrailer;
    while (length > 0) {
        size_t most = secure->sizes.cbMaximumMessage;
        size_t count = length < most ? length : most;
        char *message = malloc(header + count + trailer);
        if (message == NULL) {
            return secure_fails("out of memory");
        }
        memcpy(message + header, from, count);
        SecBuffer parts[4] = {
            {(unsigned long)header, SECBUFFER_STREAM_HEADER, message},
            {(unsigned long)count, SECBUFFER_DATA, message + header},
            {(unsigned long)trailer, SECBUFFER_STREAM_TRAILER, message + header + count},
            {0, SECBUFFER_EMPTY, NULL}};
        SecBufferDesc all = {SECBUFFER_VERSION, 4, parts};
        SECURITY_STATUS status = EncryptMessage(&secure->context, 0, &all, 0);
        if (status == SEC_E_OK) {
            size_t whole = (size_t)parts[0].cbBuffer + parts[1].cbBuffer + parts[2].cbBuffer;
            keep_bytes(&secure->out, message, whole);
        }
        free(message);
        if (status != SEC_E_OK) {
            return schannel_fails("encrypting", status);
        }
        from += count;
        length -= count;
    }
    return SECURE_DONE;
}

/* Tells the other side that nothing is missing. */
static void secure_finish(Secure *secure) {
    DWORD kind = SCHANNEL_SHUTDOWN;
    SecBuffer token = {sizeof kind, SECBUFFER_TOKEN, &kind};
    SecBufferDesc all = {SECBUFFER_VERSION, 1, &token};
    if (ApplyControlToken(&secure->context, &all) != SEC_E_OK) {
        return;
    }
    SecBuffer made = {0, SECBUFFER_TOKEN, NULL};
    SecBufferDesc out = {SECBUFFER_VERSION, 1, &made};
    DWORD got;
    InitializeSecurityContextW(&secure->credentials, &secure->context, NULL,
                               ISC_REQ_ALLOCATE_MEMORY | ISC_REQ_STREAM, 0, 0, NULL, 0, NULL, &out,
                               &got, NULL);
    if (made.pvBuffer != NULL) {
        keep_bytes(&secure->out, made.pvBuffer, made.cbBuffer);
        FreeContextBuffer(made.pvBuffer);
    }
}

static void secure_drop(Secure *secure) {
    if (secure->has_context) {
        DeleteSecurityContext(&secure->context);
    }
    if (secure->has_credentials) {
        FreeCredentialsHandle(&secure->credentials);
    }
    free(secure->plain.bytes);
}

#elif defined(__APPLE__)

/* Newer interfaces do not leave the sockets to the program. */
#pragma clang diagnostic push
#pragma clang diagnostic ignored "-Wdeprecated-declarations"

static OSStatus apple_reads(SSLConnectionRef connection, void *into, size_t *length) {
    Secure *secure = (Secure *)connection;
    size_t wanted = *length;
    *length = wanted < secure->in.length ? wanted : secure->in.length;
    if (*length > 0) {
        memcpy(into, secure->in.bytes, *length);
        drop_bytes(&secure->in, *length);
    }
    return *length < wanted ? errSSLWouldBlock : noErr;
}

static OSStatus apple_writes(SSLConnectionRef connection, const void *from, size_t *length) {
    keep_bytes(&((Secure *)connection)->out, from, *length);
    return noErr;
}

static SecureResult apple_fails(const char *action, OSStatus status) {
    snprintf(secure_problem, sizeof secure_problem, "%s failed with the code %d", action,
             (int)status);
    return SECURE_FAILED;
}

static SecureResult secure_start(Secure *secure) {
    secure->context = SSLCreateContext(NULL, kSSLClientSide, kSSLStreamType);
    if (secure->context == NULL) {
        return secure_fails("the encryption did not start");
    }
    OSStatus status = SSLSetIOFuncs(secure->context, apple_reads, apple_writes);
    if (status == noErr) {
        status = SSLSetConnection(secure->context, secure);
    }
    if (status == noErr) {
        status = SSLSetPeerDomainName(secure->context, secure->host, strlen(secure->host));
    }
    if (status == noErr) {
        status = SSLSetProtocolVersionMin(secure->context, kTLSProtocol12);
    }
    /* The certificate is checked below, as the authorities can be others. */
    if (status == noErr) {
        status = SSLSetSessionOption(secure->context, kSSLSessionOptionBreakOnServerAuth, true);
    }
    return status == noErr ? SECURE_DONE
                           : apple_fails("starting the encryption", status);
}

static SecureResult check_certificate(Secure *secure) {
    SecTrustRef trust = NULL;
    OSStatus status = SSLCopyPeerTrust(secure->context, &trust);
    if (status != noErr || trust == NULL) {
        return apple_fails("reading its certificate", status);
    }
    /* Whether it is for this name is part of what is asked. */
    CFStringRef name = CFStringCreateWithCString(NULL, secure->host, kCFStringEncodingUTF8);
    SecPolicyRef policy = name == NULL ? NULL : SecPolicyCreateSSL(true, name);
    status = policy == NULL ? errSecParam : SecTrustSetPolicies(trust, policy);
    if (status == noErr && secure->authorities.length > 0) {
        CFMutableArrayRef all = CFArrayCreateMutable(NULL, 0, &kCFTypeArrayCallBacks);
        const char *at = secure->authorities.bytes;
        Bytes one = {0};
        while (all != NULL && next_certificate(&at, &one)) {
            CFDataRef data = CFDataCreate(NULL, (const UInt8 *)one.bytes, (CFIndex)one.length);
            SecCertificateRef made = data == NULL ? NULL : SecCertificateCreateWithData(NULL, data);
            if (made != NULL) {
                CFArrayAppendValue(all, made);
                CFRelease(made);
            }
            if (data != NULL) {
                CFRelease(data);
            }
        }
        free(one.bytes);
        status = all == NULL ? errSecAllocate : SecTrustSetAnchorCertificates(trust, all);
        if (status == noErr) {
            status = SecTrustSetAnchorCertificatesOnly(trust, true);
        }
        if (all != NULL) {
            CFRelease(all);
        }
    }
    SecureResult result = SECURE_DONE;
    CFErrorRef error = NULL;
    if (status != noErr) {
        result = apple_fails("checking its certificate", status);
    } else if (!SecTrustEvaluateWithError(trust, &error)) {
        CFIndex code = error == NULL ? 0 : CFErrorGetCode(error);
        if (code == errSecCertificateExpired || code == errSecCertificateNotValidYet) {
            result = secure_fails(NOT_VALID_NOW);
        } else if (code == errSecHostNameMismatch) {
            result = secure_fails(WRONG_NAME);
        } else if (code == errSecNotTrusted || code == errSecCreateChainFailed) {
            result = secure_fails(NOT_TRUSTED);
        } else {
            result = apple_fails("checking its certificate", (OSStatus)code);
        }
    }
    if (error != NULL) {
        CFRelease(error);
    }
    if (policy != NULL) {
        CFRelease(policy);
    }
    if (name != NULL) {
        CFRelease(name);
    }
    CFRelease(trust);
    return result;
}

static SecureResult secure_handshake(Secure *secure) {
    _Bool is_checked = 0;
    for (;;) {
        OSStatus status = SSLHandshake(secure->context);
        if (status == errSSLWouldBlock) {
            return SECURE_WAITS;
        }
        if (status == errSSLPeerAuthCompleted && !is_checked) {
            is_checked = 1;
            SecureResult result = check_certificate(secure);
            if (result != SECURE_DONE) {
                return result;
            }
            continue;
        }
        return status == noErr ? SECURE_DONE
                               : apple_fails("agreeing on the encryption", status);
    }
}

static SecureResult secure_read(Secure *secure, char *into, size_t room, size_t *count) {
    OSStatus status = SSLRead(secure->context, into, room, count);
    if (*count > 0) {
        return SECURE_DONE;
    }
    if (status == errSSLWouldBlock || status == noErr) {
        return SECURE_WAITS;
    }
    if (status == errSSLClosedGraceful) {
        return SECURE_ENDED;
    }
    return apple_fails("reading what is encrypted", status);
}

static SecureResult secure_write(Secure *secure, const char *from, size_t length) {
    while (length > 0) {
        size_t count = 0;
        OSStatus status = SSLWrite(secure->context, from, length, &count);
        if (status != noErr) {
            return apple_fails("encrypting", status);
        }
        from += count;
        length -= count;
    }
    return SECURE_DONE;
}

/* Tells the other side that nothing is missing. */
static void secure_finish(Secure *secure) {
    (void)SSLClose(secure->context);
}

static void secure_drop(Secure *secure) {
    if (secure->context != NULL) {
        CFRelease(secure->context);
    }
}

#pragma clang diagnostic pop

#else

/* The functions of OpenSSL in use, which all versions since 1.1 have. */
#define OPENSSL_FUNCTIONS(F)                                                                       \
    F(const void *, TLS_client_method, (void))                                                     \
    F(void *, SSL_CTX_new, (const void *))                                                         \
    F(void, SSL_CTX_free, (void *))                                                                \
    F(long, SSL_CTX_ctrl, (void *, int, long, void *))                                             \
    F(int, SSL_CTX_set_default_verify_paths, (void *))                                             \
    F(void, SSL_CTX_set_verify, (void *, int, void *))                                             \
    F(void *, SSL_CTX_get_cert_store, (const void *))                                              \
    F(void *, SSL_new, (void *))                                                                   \
    F(void, SSL_free, (void *))                                                                    \
    F(long, SSL_ctrl, (void *, int, long, void *))                                                 \
    F(void, SSL_set_bio, (void *, void *, void *))                                                 \
    F(void, SSL_set_connect_state, (void *))                                                       \
    F(int, SSL_set1_host, (void *, const char *))                                                  \
    F(void *, SSL_get0_param, (void *))                                                            \
    F(int, SSL_do_handshake, (void *))                                                             \
    F(int, SSL_read, (void *, void *, int))                                                        \
    F(int, SSL_write, (void *, const void *, int))                                                 \
    F(int, SSL_shutdown, (void *))                                                                 \
    F(int, SSL_get_error, (const void *, int))                                                     \
    F(long, SSL_get_verify_result, (const void *))                                                 \
    F(int, X509_VERIFY_PARAM_set1_ip_asc, (void *, const char *))                                  \
    F(const char *, X509_verify_cert_error_string, (long))                                         \
    F(int, X509_STORE_add_cert, (void *, void *))                                                  \
    F(void *, PEM_read_bio_X509, (void *, void *, void *, void *))                                 \
    F(void, X509_free, (void *))                                                                   \
    F(const void *, BIO_s_mem, (void))                                                             \
    F(void *, BIO_new, (const void *))                                                             \
    F(int, BIO_free, (void *))                                                                     \
    F(int, BIO_read, (void *, void *, int))                                                        \
    F(int, BIO_write, (void *, const void *, int))                                                 \
    F(unsigned long, ERR_get_error, (void))                                                        \
    F(void, ERR_clear_error, (void))                                                               \
    F(const char *, ERR_reason_error_string, (unsigned long))

static struct {
    _Bool is_loaded;
    /* Trusts the authorities of the system. Reading them takes long, so it is kept. */
    void *context;
#define DECLARE(result, name, parameters) result(*name) parameters;
    OPENSSL_FUNCTIONS(DECLARE)
#undef DECLARE
} openssl;

static _Bool load_openssl(void) {
    static const char *const names[] = {"libssl.so.4", "libssl.so.3", "libssl.so.1.1"};
    LOCK(files_mutex);
    for (size_t i = 0; i < sizeof names / sizeof *names && !openssl.is_loaded; i++) {
        void *library = dlopen(names[i], RTLD_NOW | RTLD_LOCAL);
        if (library == NULL) {
            continue;
        }
        openssl.is_loaded = 1;
        void *found;
/* POSIX promises that a pointer to a function fits there. */
#define FIND(result, name, parameters)                                                             \
    found = dlsym(library, #name);                                                                 \
    memcpy(&openssl.name, &found, sizeof found);                                                   \
    openssl.is_loaded = openssl.is_loaded && found != NULL;
        OPENSSL_FUNCTIONS(FIND)
#undef FIND
        if (!openssl.is_loaded) {
            dlclose(library);
        }
    }
    _Bool is_loaded = openssl.is_loaded;
    UNLOCK(files_mutex);
    return is_loaded;
}

static _Bool is_address(const char *host) {
    struct in6_addr address;
    return inet_pton(AF_INET, host, &address) == 1 || inet_pton(AF_INET6, host, &address) == 1;
}

static void *new_context(void) {
    enum { SET_MIN_PROTO_VERSION = 123, TLS_1_2 = 0x0303, VERIFY_PEER = 1 };
    void *context = openssl.SSL_CTX_new(openssl.TLS_client_method());
    if (context != NULL) {
        openssl.SSL_CTX_ctrl(context, SET_MIN_PROTO_VERSION, TLS_1_2, NULL);
        openssl.SSL_CTX_set_verify(context, VERIFY_PEER, NULL);
    }
    return context;
}

/* A context that trusts only the authorities that the program gave. */
static void *context_of(const Bytes *authorities) {
    void *context = new_context();
    void *text = openssl.BIO_new(openssl.BIO_s_mem());
    if (context != NULL && text != NULL) {
        openssl.BIO_write(text, authorities->bytes, (int)authorities->length);
        void *one;
        while ((one = openssl.PEM_read_bio_X509(text, NULL, NULL, NULL)) != NULL) {
            openssl.X509_STORE_add_cert(openssl.SSL_CTX_get_cert_store(context), one);
            openssl.X509_free(one);
        }
    }
    if (text != NULL) {
        openssl.BIO_free(text);
    }
    openssl.ERR_clear_error();
    return context;
}

static SecureResult secure_start(Secure *secure) {
    enum { SET_HOST_NAME = 55 };
    if (!load_openssl()) {
        return secure_fails("encryption needs OpenSSL, which is not installed: look for "
                                    "`openssl` or `libssl` in the packages of the system");
    }
    if (secure->authorities.length > 0) {
        void *context = context_of(&secure->authorities);
        secure->ssl = context == NULL ? NULL : openssl.SSL_new(context);
        if (context != NULL) {
            openssl.SSL_CTX_free(context);
        }
    } else {
        LOCK(files_mutex);
        if (openssl.context == NULL) {
            openssl.context = new_context();
            if (openssl.context != NULL) {
                openssl.SSL_CTX_set_default_verify_paths(openssl.context);
            }
        }
        secure->ssl = openssl.context == NULL ? NULL : openssl.SSL_new(openssl.context);
        UNLOCK(files_mutex);
    }
    void *incoming = openssl.BIO_new(openssl.BIO_s_mem());
    void *outgoing = openssl.BIO_new(openssl.BIO_s_mem());
    _Bool is_set = secure->ssl != NULL && incoming != NULL && outgoing != NULL;
    if (is_set) {
        openssl.SSL_set_bio(secure->ssl, incoming, outgoing);
        secure->incoming = incoming;
        secure->outgoing = outgoing;
        openssl.SSL_set_connect_state(secure->ssl);
        /* Without this, a certificate for any other name would do. */
        if (is_address(secure->host)) {
            void *param = openssl.SSL_get0_param(secure->ssl);
            is_set = openssl.X509_VERIFY_PARAM_set1_ip_asc(param, secure->host) == 1;
        } else {
            is_set = openssl.SSL_set1_host(secure->ssl, secure->host) == 1 &&
                     openssl.SSL_ctrl(secure->ssl, SET_HOST_NAME, 0, secure->host) == 1;
        }
    } else {
        if (incoming != NULL) {
            openssl.BIO_free(incoming);
        }
        if (outgoing != NULL) {
            openssl.BIO_free(outgoing);
        }
    }
    return is_set ? SECURE_DONE : secure_fails("the encryption did not start");
}

/* Gives OpenSSL what arrived. */
static void give_openssl(Secure *secure) {
    openssl.ERR_clear_error();
    while (secure->in.length > 0) {
        int most = secure->in.length < 1 << 20 ? (int)secure->in.length : 1 << 20;
        int count = openssl.BIO_write(secure->incoming, secure->in.bytes, most);
        if (count <= 0) {
            static const char message[] = "out of memory";
            isimud_rt_panic(message, sizeof message - 1);
        }
        drop_bytes(&secure->in, (size_t)count);
    }
}

/* Takes what it wants to send, and tells what became of a call. */
static SecureResult openssl_result(Secure *secure, int result) {
    enum { WANT_READ = 2, ZERO_RETURN = 6 };
    int error = result > 0 ? 0 : openssl.SSL_get_error(secure->ssl, result);
    char bytes[4096];
    int count;
    while ((count = openssl.BIO_read(secure->outgoing, bytes, sizeof bytes)) > 0) {
        keep_bytes(&secure->out, bytes, (size_t)count);
    }
    if (result > 0) {
        return SECURE_DONE;
    }
    if (error == WANT_READ) {
        return SECURE_WAITS;
    }
    if (error == ZERO_RETURN) {
        return SECURE_ENDED;
    }
    long problem = secure->is_ready ? 0 : openssl.SSL_get_verify_result(secure->ssl);
    switch (problem) {
    case 0: break;
    case 9:
    case 10: return secure_fails(NOT_VALID_NOW);
    case 2:
    case 18:
    case 19:
    case 20:
    case 21: return secure_fails(NOT_TRUSTED);
    case 62:
    case 64: return secure_fails(WRONG_NAME);
    default:
        snprintf(secure_problem, sizeof secure_problem, "its certificate is not good: %s",
                 openssl.X509_verify_cert_error_string(problem));
        return SECURE_FAILED;
    }
    const char *reason = openssl.ERR_reason_error_string(openssl.ERR_get_error());
    snprintf(secure_problem, sizeof secure_problem, "the encryption failed: %s",
             reason == NULL ? "no reason is known" : reason);
    return SECURE_FAILED;
}

static SecureResult secure_handshake(Secure *secure) {
    give_openssl(secure);
    return openssl_result(secure, openssl.SSL_do_handshake(secure->ssl));
}

static SecureResult secure_read(Secure *secure, char *into, size_t room, size_t *count) {
    give_openssl(secure);
    int result = openssl.SSL_read(secure->ssl, into, (int)room);
    *count = result > 0 ? (size_t)result : 0;
    return openssl_result(secure, result);
}

static SecureResult secure_write(Secure *secure, const char *from, size_t length) {
    openssl.ERR_clear_error();
    SecureResult result = openssl_result(secure, openssl.SSL_write(secure->ssl, from, (int)length));
    return result == SECURE_WAITS
               ? secure_fails("the other side wants to agree on the encryption again")
               : result;
}

/* Tells the other side that nothing is missing. */
static void secure_finish(Secure *secure) {
    openssl.ERR_clear_error();
    (void)openssl_result(secure, openssl.SSL_shutdown(secure->ssl) >= 0);
    openssl.ERR_clear_error();
}

static void secure_drop(Secure *secure) {
    if (secure->ssl != NULL) {
        openssl.SSL_free(secure->ssl);
    }
}

#endif

static void free_secure(Secure *secure) {
    secure_drop(secure);
#if defined(ISIMUD_RT_THREADS) && !defined(_WIN32)
    pthread_mutex_destroy(&secure->lock);
#endif
    free(secure->in.bytes);
    free(secure->out.bytes);
    free(secure->authorities.bytes);
    free(secure);
}

/* A connection, or a server that waits for them. The program only knows its number. */
typedef struct {
    int64_t id;
    Socket socket;
    _Bool is_server;
    /* How many threads use it now. The last one frees it if it was closed. */
    int64_t users;
    _Bool is_closed;
    /* How many seconds a call waits, or 0. */
    double limit;
    /* What arrived and was not read yet: the bytes from `start` to `end`. */
    char *bytes;
    size_t start, end;
    /* What encrypts it, or NULL. */
    Secure *secure;
#ifdef ISIMUD_RT_THREADS
    Mutex reading, writing;
#endif
} NetSocket;

static NetSocket **sockets = NULL;
static size_t socket_count = 0;
static size_t socket_room = 0;

static int socket_error(void) {
#ifdef _WIN32
    int code = WSAGetLastError();
    switch (code) {
    case WSAEWOULDBLOCK: return EWOULDBLOCK;
    case WSAEINPROGRESS: return EINPROGRESS;
    case WSAEINTR: return EINTR;
    case WSAEACCES: return EACCES;
    case WSAEADDRINUSE: return EADDRINUSE;
    case WSAEADDRNOTAVAIL: return EADDRNOTAVAIL;
    case WSAENETUNREACH: return ENETUNREACH;
    case WSAEHOSTUNREACH: return EHOSTUNREACH;
    case WSAECONNABORTED: return ECONNABORTED;
    case WSAECONNRESET: return ECONNRESET;
    case WSAENOTCONN: return ENOTCONN;
    case WSAETIMEDOUT: return ETIMEDOUT;
    case WSAECONNREFUSED: return ECONNREFUSED;
    case WSAEMFILE: return EMFILE;
    default: return EIO;
    }
#else
    return errno;
#endif
}

static _Bool must_wait(int problem) {
    return problem == EWOULDBLOCK || problem == EAGAIN || problem == EINPROGRESS;
}

/* Lets the socket return at once instead of waiting, which `wait_for_socket` does. */
static void prepare_socket(Socket socket) {
#ifdef _WIN32
    u_long yes = 1;
    ioctlsocket(socket, FIONBIO, &yes);
    SetHandleInformation((HANDLE)socket, HANDLE_FLAG_INHERIT, 0);
#else
    (void)fcntl(socket, F_SETFL, fcntl(socket, F_GETFL) | O_NONBLOCK);
    (void)fcntl(socket, F_SETFD, FD_CLOEXEC);
#endif
    int on = 1;
    /* Sends small texts at once. */
    (void)setsockopt(socket, IPPROTO_TCP, TCP_NODELAY, (const char *)&on, sizeof on);
#ifdef SO_NOSIGPIPE
    (void)setsockopt(socket, SOL_SOCKET, SO_NOSIGPIPE, &on, sizeof on);
#endif
}

static void start_network(void) {
#ifdef _WIN32
    static _Bool is_started = 0;
    LOCK(files_mutex);
    WSADATA data;
    is_started = is_started || WSAStartup(MAKEWORD(2, 2), &data) == 0;
    UNLOCK(files_mutex);
#endif
}

/* Waits until a socket can be read, or written. Returns 0 when the time is over, or earlier if
 * a signal arrives. */
static _Bool wait_for_socket(Socket socket, _Bool to_write, double seconds) {
#ifdef _WIN32
    fd_set wanted, failed;
    FD_ZERO(&wanted);
    FD_ZERO(&failed);
    FD_SET(socket, &wanted);
    FD_SET(socket, &failed);
    struct timeval limit = {(long)seconds, (long)((seconds - floor(seconds)) * 1e6)};
    return select(0, to_write ? NULL : &wanted, to_write ? &wanted : NULL, &failed, &limit) != 0;
#else
    struct pollfd wanted = {socket, to_write ? POLLOUT : POLLIN, 0};
    int count = poll(&wanted, 1, (int)ceil(seconds * 1000));
    return count > 0 || (count < 0 && errno != EINTR);
#endif
}

/* The same for a socket of the program, which another thread can close meanwhile. */
static const char *await_socket(NetSocket *known, _Bool to_write) {
    double end = known->limit > 0 ? isimud_rt_time_monotonic() + known->limit : INFINITY;
    for (;;) {
        double rest = end - isimud_rt_time_monotonic();
        if (rest <= 0) {
            return to_write ? "the other side took nothing in the time that the connection waits"
                            : "nothing arrived in the time that the connection waits";
        }
        /* No system wakes up all that wait for a socket when it is closed. */
        _Bool is_ready = wait_for_socket(known->socket, to_write, rest < 0.1 ? rest : 0.1);
        LOCK(files_mutex);
        _Bool is_closed = known->is_closed;
        UNLOCK(files_mutex);
        if (is_closed) {
            return known->is_server ? "the server is closed" : "the connection is closed";
        }
        if (is_ready) {
            return NULL;
        }
    }
}

static int64_t add_socket(Socket socket, _Bool is_server) {
    static int64_t next_id = 1;
    NetSocket *known = calloc(1, sizeof *known);
    LOCK(files_mutex);
    if (known != NULL && socket_count == socket_room) {
        size_t room = socket_room == 0 ? 8 : socket_room * 2;
        NetSocket **larger = realloc(sockets, room * sizeof *larger);
        if (larger == NULL) {
            free(known);
            known = NULL;
        } else {
            sockets = larger;
            socket_room = room;
        }
    }
    if (known == NULL) {
        static const char message[] = "out of memory";
        isimud_rt_panic(message, sizeof message - 1);
    }
    known->id = next_id++;
    known->socket = socket;
    known->is_server = is_server;
#ifdef ISIMUD_RT_THREADS
#ifdef _WIN32
    InitializeSRWLock(&known->reading);
    InitializeSRWLock(&known->writing);
#else
    pthread_mutex_init(&known->reading, NULL);
    pthread_mutex_init(&known->writing, NULL);
#endif
#endif
    sockets[socket_count++] = known;
    int64_t id = known->id;
    UNLOCK(files_mutex);
    return id;
}

static void free_socket(NetSocket *known) {
    if (known->secure != NULL) {
        if (known->secure->is_ready) {
            /* If there is room for it now. Nobody waits for the end of what was closed. */
            secure_finish(known->secure);
            (void)send(known->socket, known->secure->out.bytes, (int)known->secure->out.length,
                       MSG_NOSIGNAL);
        }
        free_secure(known->secure);
    }
    close_socket(known->socket);
#if defined(ISIMUD_RT_THREADS) && !defined(_WIN32)
    pthread_mutex_destroy(&known->reading);
    pthread_mutex_destroy(&known->writing);
#endif
    free(known->bytes);
    free(known);
}

/* A socket that stays until `leave_socket`. Fails if it was closed. */
static NetSocket *use_socket(int64_t id, _Bool is_server) {
    NetSocket *known = NULL;
    LOCK(files_mutex);
    for (size_t i = 0; i < socket_count; i++) {
        if (sockets[i]->id == id) {
            known = sockets[i];
            known->users++;
        }
    }
    UNLOCK(files_mutex);
    if (known == NULL) {
        failure = text_of(is_server ? "the server is closed" : "the connection is closed");
    }
    return known;
}

static void leave_socket(NetSocket *known) {
    LOCK(files_mutex);
    _Bool is_last = --known->users == 0 && known->is_closed;
    UNLOCK(files_mutex);
    if (is_last) {
        free_socket(known);
    }
}

void isimud_rt_net_end(int64_t id) {
    NetSocket *found = NULL;
    LOCK(files_mutex);
    for (size_t i = 0; i < socket_count && found == NULL; i++) {
        if (sockets[i]->id == id) {
            found = sockets[i];
            sockets[i] = sockets[--socket_count];
            found->is_closed = 1;
            if (found->users > 0) {
                /* The other side notices it now, and the last thread frees it. */
                if (!found->is_server) {
                    (void)shutdown(found->socket, SHUT_RDWR);
                }
                found = NULL;
                break;
            }
        }
    }
    UNLOCK(files_mutex);
    if (found != NULL) {
        free_socket(found);
    }
}

/* Fails with `cannot connect to "host:port": reason`. Takes over the host. */
static void fail_with_address(const char *action, IsimudString *host, int64_t port,
                              const char *reason) {
    char ending[32];
    snprintf(ending, sizeof ending, ":%" PRId64, port);
    fail_with_file(action, isimud_rt_string_append(host, text_of(ending)), reason);
}

/* The addresses of a host. If there are none, returns NULL with the reason. */
static struct addrinfo *addresses_of(const IsimudString *host, int64_t port, int flags,
                                     const char **reason) {
    char name[256], service[8];
    if (host->length == 0 || host->length >= (int64_t)sizeof name ||
        memchr(host->bytes, 0, (size_t)host->length) != NULL) {
        *reason = "it is not the name of a computer";
        return NULL;
    }
    memcpy(name, host->bytes, (size_t)host->length);
    name[host->length] = 0;
    snprintf(service, sizeof service, "%d", (int)port);
    start_network();
    struct addrinfo hints = {.ai_family = AF_UNSPEC, .ai_socktype = SOCK_STREAM, .ai_flags = flags};
    struct addrinfo *found = NULL;
    if (getaddrinfo(name, service, &hints, &found) != 0 || found == NULL) {
        *reason = "no computer with this name was found";
        return NULL;
    }
    return found;
}

/* Connects before the time is over, or returns `NO_SOCKET` with the reason. */
static Socket connect_socket(const IsimudString *host, int64_t port, double end,
                             const char **reason) {
    Socket connected = NO_SOCKET;
    struct addrinfo *found = addresses_of(host, port, 0, reason);
    for (struct addrinfo *at = found; at != NULL && connected == NO_SOCKET; at = at->ai_next) {
        Socket new = socket(at->ai_family, at->ai_socktype, at->ai_protocol);
        if (new == NO_SOCKET) {
            *reason = strerror(socket_error());
            continue;
        }
        prepare_socket(new);
        int problem = connect(new, at->ai_addr, (socklen_t)at->ai_addrlen) == 0 ? 0 : socket_error();
        if (must_wait(problem)) {
            double rest;
            _Bool is_ready = 0;
            while (!is_ready && (rest = end - isimud_rt_time_monotonic()) > 0) {
                is_ready = wait_for_socket(new, 1, rest < 1000 ? rest : 1000);
            }
            socklen_t size = sizeof problem;
            problem = ETIMEDOUT;
            if (is_ready) {
                getsockopt(new, SOL_SOCKET, SO_ERROR, (char *)&problem, &size);
#ifdef _WIN32
                WSASetLastError(problem);
                problem = problem == 0 ? 0 : socket_error();
#endif
            }
        }
        if (problem == 0) {
            connected = new;
        } else {
            *reason = strerror(problem);
            close_socket(new);
        }
    }
    if (found != NULL) {
        freeaddrinfo(found);
    }
    return connected;
}

int64_t isimud_rt_net_open(IsimudString *host, int64_t port, double seconds) {
    const char *reason = NULL;
    double end = isimud_rt_time_monotonic() + seconds;
    Socket connected = connect_socket(host, port, end, &reason);
    if (connected == NO_SOCKET) {
        fail_with_address("cannot connect to ", host, port, reason);
        return 0;
    }
    isimud_rt_string_release(host);
    return add_socket(connected, 0);
}

int64_t isimud_rt_net_begin(IsimudString *host, int64_t port) {
    const char *reason = NULL;
    Socket listening = NO_SOCKET;
    struct addrinfo *found = addresses_of(host, port, AI_PASSIVE, &reason);
    for (struct addrinfo *at = found; at != NULL && listening == NO_SOCKET; at = at->ai_next) {
        Socket new = socket(at->ai_family, at->ai_socktype, at->ai_protocol);
        if (new == NO_SOCKET) {
            reason = strerror(socket_error());
            continue;
        }
        prepare_socket(new);
        int on = 1;
#ifdef _WIN32
        /* There, the other option would let a second program take the same port. */
        (void)setsockopt(new, SOL_SOCKET, SO_EXCLUSIVEADDRUSE, (const char *)&on, sizeof on);
#else
        /* A port that was in use a moment ago is free. */
        (void)setsockopt(new, SOL_SOCKET, SO_REUSEADDR, &on, sizeof on);
#endif
        if (bind(new, at->ai_addr, (socklen_t)at->ai_addrlen) == 0 && listen(new, SOMAXCONN) == 0) {
            listening = new;
        } else {
            reason = strerror(socket_error());
            close_socket(new);
        }
    }
    if (found != NULL) {
        freeaddrinfo(found);
    }
    if (listening == NO_SOCKET) {
        fail_with_address("cannot listen at ", host, port, reason);
        return 0;
    }
    isimud_rt_string_release(host);
    return add_socket(listening, 1);
}

int64_t isimud_rt_net_next(int64_t id) {
    NetSocket *server = use_socket(id, 1);
    if (server == NULL) {
        return 0;
    }
    const char *reason = NULL;
    Socket new = NO_SOCKET;
    /* What the program wrote so far should not wait too. */
    fflush(stdout);
    while (new == NO_SOCKET && (reason = await_socket(server, 0)) == NULL) {
        new = accept(server->socket, NULL, NULL);
        int problem = new == NO_SOCKET ? socket_error() : 0;
        /* Another thread was faster, or whoever wanted to connect gave up. */
        if (problem != 0 && !must_wait(problem) && problem != EINTR && problem != ECONNABORTED) {
            reason = strerror(problem);
            break;
        }
    }
    leave_socket(server);
    if (new == NO_SOCKET) {
        failure = text_of(reason);
        return 0;
    }
    prepare_socket(new);
    return add_socket(new, 0);
}

static IsimudString *address_text(int64_t id, _Bool is_other, int64_t *port) {
    NetSocket *known = use_socket(id, !is_other);
    if (known == NULL) {
        return NULL;
    }
    struct sockaddr_storage address;
    socklen_t size = sizeof address;
    char host[64], service[8];
    struct sockaddr *at = (struct sockaddr *)&address;
    int result = is_other ? getpeername(known->socket, at, &size)
                          : getsockname(known->socket, at, &size);
    int problem = result == 0 ? 0 : socket_error();
    if (problem == 0 && getnameinfo(at, size, host, sizeof host, service, sizeof service,
                                    NI_NUMERICHOST | NI_NUMERICSERV) != 0) {
        problem = EIO;
    }
    leave_socket(known);
    if (problem != 0) {
        failure = text_of(strerror(problem));
        return NULL;
    }
    *port = strtol(service, NULL, 10);
    char text[80];
    /* An address with colons stands in brackets. */
    snprintf(text, sizeof text, strchr(host, ':') != NULL ? "[%s]:%s" : "%s:%s", host, service);
    return text_of(text);
}

IsimudString *isimud_rt_net_address_of(int64_t id, _Bool is_other) {
    int64_t port;
    return address_text(id, is_other, &port);
}

int64_t isimud_rt_net_port_of(int64_t id) {
    int64_t port = 0;
    IsimudString *text = address_text(id, 0, &port);
    if (text != NULL) {
        isimud_rt_string_release(text);
    }
    return port;
}

void isimud_rt_net_set_limit(int64_t id, double seconds) {
    NetSocket *known = use_socket(id, 0);
    if (known != NULL) {
        LOCK(known->reading);
        LOCK(known->writing);
        known->limit = seconds > 0 ? seconds : 0;
        UNLOCK(known->writing);
        UNLOCK(known->reading);
        leave_socket(known);
    }
}

/* Sends bytes as they are. Returns why it failed, or NULL. The thread holds `writing`. */
static const char *send_raw(NetSocket *known, const char *bytes, size_t length) {
    while (length > 0) {
        const char *reason = await_socket(known, 1);
        if (reason != NULL) {
            return reason;
        }
        int most = length < 1 << 30 ? (int)length : 1 << 30;
        int64_t count = (int64_t)send(known->socket, bytes, (size_t)most, MSG_NOSIGNAL);
        if (count >= 0) {
            bytes += count;
            length -= (size_t)count;
            continue;
        }
        int problem = socket_error();
        if (!must_wait(problem) && problem != EINTR) {
            return strerror(problem);
        }
    }
    return NULL;
}

/* Sends what was encrypted. The thread holds `writing`, so that nothing changes its order. */
static const char *send_encrypted(NetSocket *known) {
    Secure *secure = known->secure;
    LOCK(secure->lock);
    Bytes ready = secure->out;
    secure->out = (Bytes){0};
    UNLOCK(secure->lock);
    const char *reason = send_raw(known, ready.bytes, ready.length);
    free(ready.bytes);
    return reason;
}

/* Encrypts and sends bytes. The thread holds `writing`. */
static const char *send_secure(NetSocket *known, const char *bytes, size_t length) {
    enum { MOST = 1 << 14 };
    Secure *secure = known->secure;
    while (length > 0) {
        size_t count = length < MOST ? length : MOST;
        LOCK(secure->lock);
        SecureResult result = secure_write(secure, bytes, count);
        UNLOCK(secure->lock);
        const char *reason = send_encrypted(known);
        if (reason != NULL) {
            return reason;
        }
        if (result != SECURE_DONE) {
            return result == SECURE_ENDED ? "the other side ended the connection" : secure_problem;
        }
        bytes += count;
        length -= count;
    }
    return NULL;
}

static void send_bytes(int64_t id, const char *bytes, int64_t length) {
    NetSocket *known = use_socket(id, 0);
    if (known == NULL) {
        return;
    }
    /* Texts of two threads do not mix. */
    LOCK(known->writing);
    const char *reason = known->secure != NULL ? send_secure(known, bytes, (size_t)length)
                                               : send_raw(known, bytes, (size_t)length);
    IsimudString *text = reason == NULL ? NULL : text_of(reason);
    UNLOCK(known->writing);
    leave_socket(known);
    if (text != NULL) {
        failure = text;
    }
}

void isimud_rt_net_send_text(int64_t id, IsimudString *text) {
    send_bytes(id, text->bytes, text->length);
    isimud_rt_string_release(text);
}

void isimud_rt_net_write_bytes(int64_t id, const char *from, int64_t length) {
    send_bytes(id, from, length);
}

/* Waits for bytes and takes them as they come. Returns how many, or 0 at the end of what the other
 * side sends, or if it fails, with the reason. */
static size_t receive_raw(NetSocket *known, char *into, const char **reason) {
    for (;;) {
        if ((*reason = await_socket(known, 0)) != NULL) {
            return 0;
        }
        int64_t count = (int64_t)recv(known->socket, into, RECEIVE_SIZE, 0);
        if (count >= 0) {
            return (size_t)count;
        }
        int problem = socket_error();
        if (!must_wait(problem) && problem != EINTR) {
            *reason = strerror(problem);
            return 0;
        }
    }
}

/* Gives the encryption the next bytes that arrive. Returns why it cannot, or NULL. */
static const char *feed_secure(NetSocket *known) {
    char bytes[RECEIVE_SIZE];
    const char *reason;
    size_t count = receive_raw(known, bytes, &reason);
    if (count == 0) {
        /* Whoever is on the way can end a connection too, but not say that all was sent. */
        return reason != NULL ? reason
                              : "the other side ended without saying so, and something may be missing";
    }
    LOCK(known->secure->lock);
    keep_bytes(&known->secure->in, bytes, count);
    UNLOCK(known->secure->lock);
    return NULL;
}

/* The same as `receive_raw`, for what is encrypted. */
static size_t receive_secure(NetSocket *known, char *into, const char **reason) {
    Secure *secure = known->secure;
    for (;;) {
        size_t count = 0;
        LOCK(secure->lock);
        SecureResult result = secure_read(secure, into, RECEIVE_SIZE, &count);
        _Bool has_answer = secure->out.length > 0;
        UNLOCK(secure->lock);
        /* An answer to the other side, such as for new keys. A thread that sends now does not
         * have to wait for it: the next one takes it along. */
        if (has_answer && TRY_LOCK(known->writing)) {
            (void)send_encrypted(known);
            UNLOCK(known->writing);
        }
        if (result == SECURE_DONE && count > 0) {
            return count;
        }
        if (result == SECURE_ENDED) {
            return 0;
        }
        if (result == SECURE_FAILED) {
            *reason = secure_problem;
            return 0;
        }
        if ((*reason = feed_secure(known)) != NULL) {
            return 0;
        }
    }
}

/* Waits for bytes if none are left. Returns how many there are, or 0 at the end of what the
 * other side sends, or if it fails, with the reason. The thread holds `reading`. */
static size_t receive(NetSocket *known, const char **reason) {
    if (known->bytes == NULL) {
        known->bytes = malloc(RECEIVE_SIZE);
        if (known->bytes == NULL) {
            *reason = strerror(ENOMEM);
            return 0;
        }
    }
    if (known->start == known->end) {
        size_t count = known->secure != NULL ? receive_secure(known, known->bytes, reason)
                                             : receive_raw(known, known->bytes, reason);
        known->start = 0;
        known->end = count;
    }
    return known->end - known->start;
}

/* Agrees with the other side on the encryption, and checks who it is. */
static const char *begin_secure(NetSocket *known, double end) {
    Secure *secure = known->secure;
    SecureResult result = secure_start(secure);
    while (result == SECURE_DONE && !secure->is_ready) {
        result = secure_handshake(secure);
        known->limit = end - isimud_rt_time_monotonic();
        if (known->limit <= 0) {
            known->limit = 1e-9;
        }
        /* If it failed, the other side should know why. */
        const char *reason = send_encrypted(known);
        if (result == SECURE_WAITS) {
            reason = reason != NULL ? reason : feed_secure(known);
            result = SECURE_DONE;
        } else if (result == SECURE_DONE) {
            secure->is_ready = 1;
        }
        if (result == SECURE_DONE && reason != NULL) {
            return reason;
        }
    }
    known->limit = 0;
    if (result == SECURE_ENDED) {
        return "the other side ended the connection";
    }
    return result == SECURE_DONE ? NULL : secure_problem;
}

int64_t isimud_rt_net_open_secure(IsimudString *host, int64_t port, double seconds,
                                IsimudString *authorities) {
    double end = isimud_rt_time_monotonic() + seconds;
    Secure *secure = calloc(1, sizeof *secure);
    if (secure == NULL) {
        static const char message[] = "out of memory";
        isimud_rt_panic(message, sizeof message - 1);
    }
#ifdef ISIMUD_RT_THREADS
#ifdef _WIN32
    InitializeSRWLock(&secure->lock);
#else
    pthread_mutex_init(&secure->lock, NULL);
#endif
#endif
    const char *reason = NULL;
    if (authorities->length > 0) {
        keep_bytes(&secure->authorities, authorities->bytes, (size_t)authorities->length);
        keep_bytes(&secure->authorities, "", 1);
        if (strstr(secure->authorities.bytes, "-----BEGIN CERTIFICATE-----") == NULL) {
            reason = "there is no certificate in `authorities`";
        }
    }
    isimud_rt_string_release(authorities);
    Socket connected = reason != NULL ? NO_SOCKET : connect_socket(host, port, end, &reason);
    if (connected == NO_SOCKET) {
        free_secure(secure);
        fail_with_address("cannot connect to ", host, port, reason);
        return 0;
    }
    /* `connect_socket` checked how long it is. */
    memcpy(secure->host, host->bytes, (size_t)host->length);
    int64_t id = add_socket(connected, 0);
    NetSocket *known = use_socket(id, 0);
    known->secure = secure;
    reason = begin_secure(known, end);
    if (reason != NULL) {
        fail_with_address("cannot connect to ", host, port, reason);
        isimud_rt_net_end(id);
        id = 0;
    } else {
        isimud_rt_string_release(host);
    }
    leave_socket(known);
    return id;
}

/* Reads until the end of a line, or until the other side ends. */
static IsimudString *receive_text(int64_t id, _Bool is_line, int64_t most) {
    NetSocket *known = use_socket(id, 0);
    if (known == NULL) {
        return NULL;
    }
    fflush(stdout);
    IsimudString *text = new_string("", 0, 256);
    const char *reason = NULL;
    _Bool has_ended = 0;
    LOCK(known->reading);
    while (!has_ended && reason == NULL) {
        size_t count = receive(known, &reason);
        if (count == 0) {
            break;
        }
        const char *from = known->bytes + known->start;
        const char *stop = is_line ? memchr(from, '\n', count) : NULL;
        if (stop != NULL) {
            count = (size_t)(stop - from) + 1;
            has_ended = 1;
        }
        known->start += count;
        /* The end of a line is not part of it. */
        if ((int64_t)count - (is_line && has_ended) > most - text->length) {
            reason = is_line ? "a line has more than 1048576 bytes"
                             : "the other side sent more than `read_all` takes";
            break;
        }
        while (room_of(text) - text->length < (int64_t)count) {
            /* `grow` makes room only when there is none. */
            int64_t length = text->length;
            text->length = room_of(text);
            text = grow(text);
            text->length = length;
        }
        memcpy(text->bytes + text->length, from, count);
        text->length += (int64_t)count;
    }
    UNLOCK(known->reading);
    leave_socket(known);
    if (reason == NULL && is_line && !has_ended && text->length == 0) {
        reason = "the other side ended the connection";
    }
    if (is_line && has_ended && reason == NULL) {
        text->length--;
        if (text->length > 0 && text->bytes[text->length - 1] == '\r') {
            text->length--;
        }
    }
    if (reason == NULL && !is_utf8(text->bytes, text->length)) {
        reason = "what arrived is not UTF-8 text";
    }
    if (reason != NULL) {
        isimud_rt_string_release(text);
        failure = text_of(reason);
        return NULL;
    }
    return text;
}

IsimudString *isimud_rt_net_line(int64_t id) {
    return receive_text(id, 1, LONGEST_LINE);
}

IsimudString *isimud_rt_net_rest(int64_t id, int64_t most) {
    return receive_text(id, 0, most);
}

int64_t isimud_rt_net_read_bytes(int64_t id, char *into, int64_t room) {
    NetSocket *known = use_socket(id, 0);
    if (known == NULL) {
        return 0;
    }
    const char *reason = NULL;
    size_t count = 0;
    LOCK(known->reading);
    if (room > 0) {
        count = receive(known, &reason);
        count = count < (size_t)room ? count : (size_t)room;
        if (count > 0) {
            memcpy(into, known->bytes + known->start, count);
            known->start += count;
        }
    }
    UNLOCK(known->reading);
    leave_socket(known);
    if (reason != NULL) {
        failure = text_of(reason);
    }
    return (int64_t)count;
}

void isimud_rt_net_end_sending(int64_t id) {
    NetSocket *known = use_socket(id, 0);
    if (known == NULL) {
        return;
    }
    if (known->secure != NULL) {
        /* Before TLS 1.3 the other side ends too, and not all systems can read after it. */
        leave_socket(known);
        failure = text_of("an encrypted connection ends in both directions at once, with `close`");
        return;
    }
    LOCK(known->writing);
    int problem = shutdown(known->socket, SHUT_WR) == 0 ? 0 : socket_error();
    UNLOCK(known->writing);
    leave_socket(known);
    if (problem != 0) {
        failure = text_of(strerror(problem));
    }
}

/* Of `std.http`, declared in library/std/http.imud. */
int64_t isimud_rt_http_byte_count(IsimudString *text) {
    int64_t count = text->length;
    isimud_rt_string_release(text);
    return count;
}

/* The rest of `std.env`. */

/* What a variable of the system holds, or NULL. */
static IsimudString *variable(IsimudString *name) {
    const char *reason;
    IsimudString *text = NULL;
    _Bool is_text = 1;
    PathCharacter *key = system_path(name, "", &reason);
    if (key == NULL) {
        return NULL;
    }
#ifdef _WIN32
    DWORD size = GetEnvironmentVariableW(key, NULL, 0);
    wchar_t *held = size > 0 ? malloc(size * sizeof *held) : NULL;
    if (held != NULL && GetEnvironmentVariableW(key, held, size) < size) {
        int length = WideCharToMultiByte(CP_UTF8, WC_ERR_INVALID_CHARS, held, -1, NULL, 0, NULL, NULL);
        is_text = length > 0;
        if (is_text) {
            text = new_string("", 0, length);
            WideCharToMultiByte(CP_UTF8, 0, held, -1, text->bytes, length, NULL, NULL);
            text->length = length - 1;
        }
    }
    free(held);
#else
    LOCK(variables_mutex);
    const char *held = getenv(key);
    if (held != NULL) {
        is_text = is_utf8(held, (int64_t)strlen(held));
        text = is_text ? text_of(held) : NULL;
    }
    UNLOCK(variables_mutex);
#endif
    free(key);
    if (!is_text) {
        static const char message[] = "a variable of the system is not UTF-8 text";
        isimud_rt_panic(message, sizeof message - 1);
    }
    return text;
}

_Bool isimud_rt_env_has(IsimudString *name) {
    IsimudString *text = variable(name);
    _Bool has = text != NULL;
    if (has) {
        isimud_rt_string_release(text);
    }
    isimud_rt_string_release(name);
    return has;
}

IsimudString *isimud_rt_env_get(IsimudString *name, IsimudString *otherwise) {
    IsimudString *text = variable(name);
    isimud_rt_string_release(name);
    if (text == NULL) {
        return otherwise;
    }
    isimud_rt_string_release(otherwise);
    return text;
}

/* Changes a variable of the system, or takes it away if `value` is NULL. */
static void change_variable(IsimudString *name, IsimudString *value) {
    const char *reason = NULL;
    PathCharacter *key = NULL;
    PathCharacter *held = NULL;
    size_t length = (size_t)name->length;
    if (length == 0 || memchr(name->bytes, 0, length) != NULL ||
        memchr(name->bytes, '=', length) != NULL) {
        reason = "a name needs text without `=` and zero bytes";
    } else if (value != NULL && memchr(value->bytes, 0, (size_t)value->length) != NULL) {
        reason = "a value cannot contain a zero byte";
    } else {
        key = system_path(name, "", &reason);
        held = value == NULL ? NULL : system_path(value, "", &reason);
    }
    if (reason == NULL) {
#ifdef _WIN32
        if (!SetEnvironmentVariableW(key, held) &&
            !(value == NULL && GetLastError() == ERROR_ENVVAR_NOT_FOUND)) {
            reason = system_reason();
        }
#else
        LOCK(variables_mutex);
        if ((value == NULL ? unsetenv(key) : setenv(key, held, 1)) != 0) {
            reason = strerror(errno);
        }
        UNLOCK(variables_mutex);
#endif
    }
    free(key);
    free(held);
    isimud_rt_string_release(value);
    if (reason != NULL) {
        fail_with_file("cannot change the variable ", name, reason);
        return;
    }
    isimud_rt_string_release(name);
}

void isimud_rt_env_set(IsimudString *name, IsimudString *value) {
    change_variable(name, value);
}

void isimud_rt_env_remove(IsimudString *name) {
    change_variable(name, NULL);
}

/* The functions of `std.os`, declared in library/std/os.imud. */

IsimudString *isimud_rt_os_name(void) {
#ifdef _WIN32
    return text_of("windows");
#elif defined(__APPLE__)
    return text_of("macos");
#else
    return text_of("linux");
#endif
}

IsimudString *isimud_rt_os_architecture(void) {
#if defined(__aarch64__) || defined(_M_ARM64)
    return text_of("aarch64");
#else
    return text_of("x86_64");
#endif
}

/* What the system says as text. Fails without it, or if it is not UTF-8. */
static IsimudString *system_text(const char *text, const char *what) {
    if (text != NULL && is_utf8(text, (int64_t)strlen(text))) {
        return text_of(text);
    }
    failure = isimud_rt_string_append(text_of("the system does not tell "), text_of(what));
    return NULL;
}

#ifdef _WIN32
static IsimudString *wide_system_text(const wchar_t *text, const char *what) {
    /* Each unit of UTF-16 takes up to 3 bytes. */
    char bytes[1024];
    int count = text == NULL ? 0
                             : WideCharToMultiByte(CP_UTF8, WC_ERR_INVALID_CHARS, text, -1, bytes,
                                                   sizeof bytes, NULL, NULL);
    return system_text(count > 0 ? bytes : NULL, what);
}
#endif

IsimudString *isimud_rt_os_version(void) {
    static const char what[] = "its version";
#ifdef _WIN32
    /* The documented functions tell old programs an old version. */
    typedef LONG(WINAPI * GetVersionFunction)(OSVERSIONINFOW *);
    HMODULE library = GetModuleHandleW(L"ntdll.dll");
    GetVersionFunction get_version =
        library == NULL ? NULL
                        : (GetVersionFunction)(void *)GetProcAddress(library, "RtlGetVersion");
    OSVERSIONINFOW version = {.dwOSVersionInfoSize = sizeof version};
    if (get_version == NULL || get_version(&version) != 0) {
        return system_text(NULL, what);
    }
    char text[64];
    snprintf(text, sizeof text, "%lu.%lu.%lu", version.dwMajorVersion, version.dwMinorVersion,
             version.dwBuildNumber);
    return system_text(text, what);
#elif defined(__APPLE__)
    char text[64] = "";
    size_t size = sizeof text - 1;
    int result = sysctlbyname("kern.osproductversion", text, &size, NULL, 0);
    return system_text(result == 0 ? text : NULL, what);
#else
    struct utsname names;
    return system_text(uname(&names) == 0 ? names.release : NULL, what);
#endif
}

int64_t isimud_rt_os_processors(void) {
    int64_t count = 0;
#ifdef _WIN32
    count = (int64_t)GetActiveProcessorCount(ALL_PROCESSOR_GROUPS);
#else
#ifndef __APPLE__
    /* A program can be limited to some of them. */
    cpu_set_t usable;
    if (sched_getaffinity(0, sizeof usable, &usable) == 0) {
        count = CPU_COUNT(&usable);
    }
#endif
    if (count < 1) {
        count = (int64_t)sysconf(_SC_NPROCESSORS_ONLN);
    }
#endif
    return count < 1 ? 1 : count;
}

/* The memory of the computer, or what is left of it. -1 if the system does not tell. */
static int64_t memory_of_system(_Bool only_free) {
#ifdef _WIN32
    MEMORYSTATUSEX status = {.dwLength = sizeof status};
    if (!GlobalMemoryStatusEx(&status)) {
        return -1;
    }
    return (int64_t)(only_free ? status.ullAvailPhys : status.ullTotalPhys);
#elif defined(__APPLE__)
    if (!only_free) {
        int64_t bytes = 0;
        size_t size = sizeof bytes;
        return sysctlbyname("hw.memsize", &bytes, &size, NULL, 0) == 0 ? bytes : -1;
    }
    vm_statistics64_data_t pages;
    mach_msg_type_number_t count = HOST_VM_INFO64_COUNT;
    if (host_statistics64(mach_host_self(), HOST_VM_INFO64, (host_info64_t)&pages, &count) !=
        KERN_SUCCESS) {
        return -1;
    }
    /* The system gives away the inactive ones when a program needs them. */
    return ((int64_t)pages.free_count + (int64_t)pages.inactive_count) * (int64_t)getpagesize();
#else
    const char *wanted = only_free ? "MemAvailable: %" SCNd64 : "MemTotal: %" SCNd64;
    FILE *file = fopen("/proc/meminfo", "re");
    int64_t kilobytes = -1;
    char line[256];
    while (file != NULL && fgets(line, sizeof line, file) != NULL &&
           sscanf(line, wanted, &kilobytes) != 1) {
    }
    if (file != NULL) {
        fclose(file);
    }
    return kilobytes < 0 ? -1 : kilobytes * 1024;
#endif
}

static int64_t known_memory(_Bool only_free) {
    int64_t bytes = memory_of_system(only_free);
    if (bytes < 0) {
        failure = text_of("the system does not tell how much memory it has");
        return 0;
    }
    return bytes;
}

int64_t isimud_rt_os_memory(void) {
    return known_memory(0);
}

int64_t isimud_rt_os_free_memory(void) {
    return known_memory(1);
}

#ifndef _WIN32
/* The name of the user, or their folder. */
static IsimudString *account(_Bool is_folder, const char *what) {
    static const size_t size = 1 << 16;
    char *room = malloc(size);
    struct passwd entry;
    struct passwd *found = NULL;
    if (room != NULL && getpwuid_r(geteuid(), &entry, room, size, &found) != 0) {
        found = NULL;
    }
    IsimudString *text =
        system_text(found == NULL ? NULL : is_folder ? found->pw_dir : found->pw_name, what);
    free(room);
    return text;
}
#endif

IsimudString *isimud_rt_os_user(void) {
    static const char what[] = "the name of the user";
#ifdef _WIN32
    wchar_t name[257];
    DWORD size = sizeof name / sizeof *name;
    return wide_system_text(GetUserNameW(name, &size) ? name : NULL, what);
#else
    return account(0, what);
#endif
}

IsimudString *isimud_rt_os_account_folder(void) {
    static const char what[] = "the folder of the user";
#ifdef _WIN32
    /* Windows sets a variable for it in every program. */
    return system_text(NULL, what);
#else
    return account(1, what);
#endif
}

IsimudString *isimud_rt_os_computer(void) {
    static const char what[] = "the name of the computer";
#ifdef _WIN32
    wchar_t name[256];
    DWORD size = sizeof name / sizeof *name;
    return wide_system_text(GetComputerNameExW(ComputerNameDnsHostname, name, &size) ? name : NULL,
                            what);
#else
    char name[256];
    int result = gethostname(name, sizeof name);
    name[sizeof name - 1] = 0;
    return system_text(result == 0 ? name : NULL, what);
#endif
}

#ifdef _WIN32
static _Bool has_program_ending(const wchar_t *name) {
    static const wchar_t *const endings[] = {L".exe", L".com", L".bat", L".cmd"};
    size_t length = wcslen(name);
    for (size_t i = 0; i < sizeof endings / sizeof *endings; i++) {
        if (length >= 4 && _wcsicmp(name + length - 4, endings[i]) == 0) {
            return 1;
        }
    }
    return 0;
}
#endif

_Bool isimud_rt_os_may(IsimudString *path, int64_t action) {
    const char *reason;
    _Bool may = 0;
    PathCharacter *name = system_path(path, "", &reason);
    if (name != NULL) {
#ifdef _WIN32
        /* Only opening it takes all rules of the system into account. */
        DWORD access = action == 1   ? FILE_GENERIC_READ
                       : action == 2 ? FILE_GENERIC_WRITE
                                     : FILE_GENERIC_EXECUTE;
        HANDLE file = CreateFileW(name, access,
                                  FILE_SHARE_READ | FILE_SHARE_WRITE | FILE_SHARE_DELETE, NULL,
                                  OPEN_EXISTING, FILE_FLAG_BACKUP_SEMANTICS, NULL);
        if (file != INVALID_HANDLE_VALUE) {
            CloseHandle(file);
            DWORD attributes = GetFileAttributesW(name);
            may = action != 3 || (attributes & FILE_ATTRIBUTE_DIRECTORY) != 0 ||
                  has_program_ending(name);
        }
#else
        may = access(name, action == 1 ? R_OK : action == 2 ? W_OK : X_OK) == 0;
#endif
    }
    free(name);
    isimud_rt_string_release(path);
    return may;
}

/* Returns the reason why it failed, or NULL. */
static const char *change_mode(const PathCharacter *name, _Bool is_run, _Bool allowed) {
#ifdef _WIN32
    if (is_run) {
        return "Windows runs what has the ending of a program, such as `.exe`";
    }
    DWORD attributes = GetFileAttributesW(name);
    if (attributes == INVALID_FILE_ATTRIBUTES) {
        return system_reason();
    }
    attributes = allowed ? attributes & ~(DWORD)FILE_ATTRIBUTE_READONLY
                         : attributes | FILE_ATTRIBUTE_READONLY;
    return SetFileAttributesW(name, attributes) ? NULL : system_reason();
#else
    /* With an open file, nobody can put another one in its place between the two steps. */
    int flags = O_NONBLOCK | O_NOCTTY | O_CLOEXEC;
    int file = open(name, O_RDONLY | flags);
    if (file < 0 && errno == EACCES) {
        file = open(name, O_WRONLY | flags);
    }
    struct stat status;
    if (file < 0 || fstat(file, &status) != 0) {
        const char *reason = strerror(errno);
        if (file >= 0) {
            close(file);
        }
        return reason;
    }
    mode_t mode = status.st_mode & 07777;
    if (is_run) {
        /* The bits to run are two places after those to read. */
        mode = allowed ? mode | (mode & 0444) >> 2 : mode & ~(mode_t)0111;
    } else {
        mode = allowed ? mode | 0200 : mode & ~(mode_t)0222;
    }
    const char *reason = fchmod(file, mode) == 0 ? NULL : strerror(errno);
    close(file);
    return reason;
#endif
}

static void set_mode(IsimudString *path, _Bool is_run, _Bool allowed) {
    const char *reason = NULL;
    PathCharacter *name = system_path(path, "", &reason);
    if (name != NULL) {
        reason = change_mode(name, is_run, allowed);
        free(name);
    }
    if (reason != NULL) {
        fail_with_file("cannot change ", path, reason);
        return;
    }
    isimud_rt_string_release(path);
}

void isimud_rt_os_set_writable(IsimudString *path, _Bool allowed) {
    set_mode(path, 0, allowed);
}

void isimud_rt_os_set_runnable(IsimudString *path, _Bool allowed) {
    set_mode(path, 1, allowed);
}

void isimud_rt_os_make_link(IsimudString *place, IsimudString *target, _Bool is_folder) {
    const char *reason = NULL;
    PathCharacter *name = system_path(place, "", &reason);
    PathCharacter *to = system_path(target, "", &reason);
    if (name != NULL && to != NULL) {
#ifdef _WIN32
        /* Links with `/` lead nowhere. */
        for (wchar_t *at = to; *at != 0; at++) {
            *at = *at == L'/' ? L'\\' : *at;
        }
        DWORD kind = (is_folder ? SYMBOLIC_LINK_FLAG_DIRECTORY : 0) |
                     0x2; /* SYMBOLIC_LINK_FLAG_ALLOW_UNPRIVILEGED_CREATE */
        if (!CreateSymbolicLinkW(name, to, kind)) {
            reason = GetLastError() == ERROR_PRIVILEGE_NOT_HELD
                         ? "this user may not make links; the developer mode of Windows allows it"
                         : system_reason();
        }
#else
        (void)is_folder;
        if (symlink(to, name) != 0) {
            reason = strerror(errno);
        }
#endif
    }
    free(name);
    free(to);
    isimud_rt_string_release(target);
    if (reason != NULL) {
        fail_with_file("cannot create ", place, reason);
        return;
    }
    isimud_rt_string_release(place);
}

#ifdef _WIN32
/* What a link of Windows holds, which only its headers for drivers declare. */
typedef struct {
    ULONG tag;
    USHORT size;
    USHORT reserved;
    USHORT target_start, target_size;
    USHORT shown_start, shown_size;
    /* The names, after 4 bytes with flags if it is a symbolic link. */
    unsigned char rest[];
} LinkContent;

/* The target of a link, for `free`, or NULL with the reason. */
static wchar_t *read_link(const wchar_t *name, const char **reason) {
    HANDLE file = CreateFileW(name, 0, FILE_SHARE_READ | FILE_SHARE_WRITE | FILE_SHARE_DELETE, NULL,
                              OPEN_EXISTING,
                              FILE_FLAG_BACKUP_SEMANTICS | FILE_FLAG_OPEN_REPARSE_POINT, NULL);
    if (file == INVALID_HANDLE_VALUE) {
        *reason = system_reason();
        return NULL;
    }
    static const DWORD room = 16 << 10; /* The most that a link can have. */
    LinkContent *content = malloc(room);
    DWORD size = 0;
    wchar_t *target = NULL;
    if (content == NULL) {
        *reason = strerror(ENOMEM);
    } else if (!DeviceIoControl(file, FSCTL_GET_REPARSE_POINT, NULL, 0, content, room, &size,
                                NULL) ||
               (content->tag != IO_REPARSE_TAG_SYMLINK &&
                content->tag != IO_REPARSE_TAG_MOUNT_POINT)) {
        *reason = "it is not a link";
    } else {
        const unsigned char *names = content->rest + (content->tag == IO_REPARSE_TAG_SYMLINK ? 4 : 0);
        target = malloc((size_t)content->shown_size + sizeof *target);
        if (target == NULL) {
            *reason = strerror(ENOMEM);
        } else {
            memcpy(target, names + content->shown_start, content->shown_size);
            target[content->shown_size / sizeof *target] = 0;
        }
    }
    free(content);
    CloseHandle(file);
    return target;
}
#endif

IsimudString *isimud_rt_os_link_target(IsimudString *place) {
    const char *reason = NULL;
    IsimudString *target = NULL;
    PathCharacter *name = system_path(place, "", &reason);
    if (name != NULL) {
#ifdef _WIN32
        wchar_t *found = read_link(name, &reason);
        if (found != NULL) {
            target = text_of_path(found);
            reason = target == NULL ? "the path is not UTF-8 text" : NULL;
        }
#else
        size_t room = 256;
        char *bytes = NULL;
        ssize_t count = 0;
        do {
            free(bytes);
            room *= 2;
            bytes = malloc(room);
            count = bytes == NULL ? -1 : readlink(name, bytes, room);
            /* A target that fills all of it may have been cut. */
        } while (count == (ssize_t)room);
        if (count < 0) {
            reason = bytes != NULL && errno == EINVAL ? "it is not a link" : strerror(errno);
        } else if (!is_utf8(bytes, (int64_t)count)) {
            reason = "the path is not UTF-8 text";
        } else {
            target = new_string(bytes, (int64_t)count, (int64_t)count);
        }
        free(bytes);
#endif
        free(name);
    }
    if (reason != NULL) {
        fail_with_file("cannot read ", place, reason);
        return NULL;
    }
    isimud_rt_string_release(place);
    return target;
}

/* Whether the program was asked to stop, and whether it wants to know. What sets the first can
 * interrupt any other code. */
static _Atomic int is_stopping = 0;
static _Atomic int watches_stops = 0;

#ifdef _WIN32
static BOOL WINAPI note_stop(DWORD event) {
    if (is_stopping != 0) {
        return FALSE;
    }
    is_stopping = 1;
    if (event != CTRL_C_EVENT && event != CTRL_BREAK_EVENT) {
        /* Windows ends the program as soon as this returns, or a few seconds later. */
        Sleep(INFINITE);
    }
    return TRUE;
}
#else
static void note_stop(int number) {
    if (is_stopping != 0) {
        signal(number, SIG_DFL);
        raise(number);
        return;
    }
    is_stopping = 1;
}
#endif

_Bool isimud_rt_os_should_stop(void) {
    if (watches_stops == 0) {
        watches_stops = 1;
#ifdef _WIN32
        SetConsoleCtrlHandler(note_stop, TRUE);
#else
        static const int numbers[] = {SIGINT, SIGTERM, SIGHUP};
        for (size_t i = 0; i < sizeof numbers / sizeof *numbers; i++) {
            struct sigaction action;
            /* What started the program can have chosen that it ignores one, as `nohup` does. */
            if (sigaction(numbers[i], NULL, &action) == 0 && action.sa_handler == SIG_DFL) {
                memset(&action, 0, sizeof action);
                action.sa_handler = note_stop;
                action.sa_flags = SA_RESTART;
                sigemptyset(&action.sa_mask);
                sigaction(numbers[i], &action, NULL);
            }
        }
#endif
    }
    return is_stopping != 0;
}

/* The functions of `std.os.linux`, declared in library/std/os/linux.imud. */

void isimud_rt_os_linux_send(int64_t id, int64_t number) {
#ifdef __linux__
    int problem = id > INT32_MAX ? ESRCH : number < 0 || number > INT32_MAX ? EINVAL : 0;
    if (problem == 0 && kill((pid_t)id, (int)number) != 0) {
        problem = errno;
    }
    if (problem != 0) {
        char message[96];
        snprintf(message, sizeof message, "cannot send signal %" PRId64 " to program %" PRId64 ": ",
                 number, id);
        failure = isimud_rt_string_append(text_of(message), text_of(strerror(problem)));
    }
#else
    (void)id;
    (void)number;
    failure = text_of("`std.os.linux` only works on Linux");
#endif
}

/* The functions of `std.os.windows`, declared in library/std/os/windows.imud. */

#ifdef _WIN32

/* Fails with `cannot read "key\name": reason`, and releases both. */
static void fail_with_value(const char *action, IsimudString *key, IsimudString *name, LSTATUS code) {
    const char *reason = "a key starts with a name such as `HKEY_CURRENT_USER`";
    if (code == ERROR_UNSUPPORTED_TYPE) {
        reason = "the value is of another kind";
    } else if (code == ERROR_KEY_HAS_CHILDREN) {
        reason = "there are other keys inside";
    } else if (code == ERROR_NO_UNICODE_TRANSLATION) {
        reason = "it is not valid text";
    } else if (code == ERROR_FILE_NOT_FOUND) {
        reason = "it does not exist";
    } else if (code == ERROR_INVALID_PARAMETER) {
        reason = "it cannot contain a zero byte";
    } else if (code != ERROR_BAD_PATHNAME) {
        SetLastError((DWORD)code);
        reason = system_reason();
    }
    if (name != NULL) {
        key = isimud_rt_string_append(isimud_rt_string_append(key, text_of("\\")), name);
    }
    fail_with_file(action, key, reason);
}

/* The text in UTF-16, for `free`. A zero in it would cut it, so that is an error. */
static LSTATUS wide_text(const IsimudString *text, wchar_t **wide) {
    if (memchr(text->bytes, 0, (size_t)text->length) != NULL || text->length > INT32_MAX / 4) {
        return ERROR_INVALID_PARAMETER;
    }
    int count = text->length == 0 ? 0
                                  : MultiByteToWideChar(CP_UTF8, 0, text->bytes, (int)text->length,
                                                        NULL, 0);
    *wide = malloc(((size_t)count + 1) * sizeof **wide);
    if (*wide == NULL) {
        return ERROR_NOT_ENOUGH_MEMORY;
    }
    if (count > 0) {
        MultiByteToWideChar(CP_UTF8, 0, text->bytes, (int)text->length, *wide, count);
    }
    (*wide)[count] = 0;
    return ERROR_SUCCESS;
}

/* NULL if it is not valid. */
static IsimudString *text_of_wide(const wchar_t *wide) {
    int size = WideCharToMultiByte(CP_UTF8, WC_ERR_INVALID_CHARS, wide, -1, NULL, 0, NULL, NULL);
    if (size <= 0) {
        return NULL;
    }
    IsimudString *text = new_string("", 0, size);
    WideCharToMultiByte(CP_UTF8, 0, wide, -1, text->bytes, size, NULL, NULL);
    text->length = size - 1;
    return text;
}

/* Splits `HKEY_CURRENT_USER\Software` into its root and the rest, which `free` releases. */
static LSTATUS find_root(const IsimudString *key, HKEY *root, wchar_t **rest) {
    static const struct {
        const wchar_t *name, *short_name;
        HKEY key;
    } roots[] = {
        {L"HKEY_CURRENT_USER", L"HKCU", HKEY_CURRENT_USER},
        {L"HKEY_LOCAL_MACHINE", L"HKLM", HKEY_LOCAL_MACHINE},
        {L"HKEY_CLASSES_ROOT", L"HKCR", HKEY_CLASSES_ROOT},
        {L"HKEY_USERS", L"HKU", HKEY_USERS},
        {L"HKEY_CURRENT_CONFIG", L"HKCC", HKEY_CURRENT_CONFIG},
    };
    LSTATUS code = wide_text(key, rest);
    if (code != ERROR_SUCCESS) {
        return code;
    }
    size_t length = wcscspn(*rest, L"\\");
    for (size_t i = 0; i < sizeof roots / sizeof *roots; i++) {
        if ((length == wcslen(roots[i].name) && _wcsnicmp(*rest, roots[i].name, length) == 0) ||
            (length == wcslen(roots[i].short_name) &&
             _wcsnicmp(*rest, roots[i].short_name, length) == 0)) {
            *root = roots[i].key;
            size_t skipped = (*rest)[length] == 0 ? length : length + 1;
            memmove(*rest, *rest + skipped, (wcslen(*rest + skipped) + 1) * sizeof **rest);
            return ERROR_SUCCESS;
        }
    }
    free(*rest);
    *rest = NULL;
    return ERROR_BAD_PATHNAME;
}

/* Opens a key, or makes it. */
static LSTATUS open_key(const IsimudString *key, REGSAM rights, _Bool makes, HKEY *found) {
    HKEY root = NULL;
    wchar_t *rest = NULL;
    LSTATUS code = find_root(key, &root, &rest);
    if (code == ERROR_SUCCESS && makes) {
        code = RegCreateKeyExW(root, rest, 0, NULL, 0, rights, NULL, found, NULL);
    } else if (code == ERROR_SUCCESS) {
        code = RegOpenKeyExW(root, rest, 0, rights, found);
    }
    free(rest);
    return code;
}

/* Opens the key of a value, whose name in UTF-16 `free` releases. */
static LSTATUS open_value(const IsimudString *key, const IsimudString *name, REGSAM rights, _Bool makes,
                          HKEY *found, wchar_t **wide_name) {
    LSTATUS code = wide_text(name, wide_name);
    return code == ERROR_SUCCESS ? open_key(key, rights, makes, found) : code;
}

int64_t isimud_rt_os_windows_kind_of(IsimudString *key, IsimudString *name) {
    HKEY found = NULL;
    wchar_t *wide_name = NULL;
    DWORD kind = REG_NONE;
    LSTATUS code = open_value(key, name, KEY_QUERY_VALUE, 0, &found, &wide_name);
    if (code == ERROR_SUCCESS) {
        code = RegQueryValueExW(found, wide_name, NULL, &kind, NULL, NULL);
        RegCloseKey(found);
    }
    free(wide_name);
    if (code != ERROR_SUCCESS && code != ERROR_FILE_NOT_FOUND) {
        fail_with_value("cannot read ", key, name, code);
        return 0;
    }
    isimud_rt_string_release(key);
    isimud_rt_string_release(name);
    return code != ERROR_SUCCESS                     ? 0
           : kind == REG_SZ || kind == REG_EXPAND_SZ ? 1
           : kind == REG_DWORD || kind == REG_QWORD  ? 2
                                                     : 3;
}

IsimudString *isimud_rt_os_windows_read_text(IsimudString *key, IsimudString *name) {
    HKEY found = NULL;
    wchar_t *wide_name = NULL, *value = NULL;
    IsimudString *text = NULL;
    LSTATUS code = open_value(key, name, KEY_QUERY_VALUE, 0, &found, &wide_name);
    if (code == ERROR_SUCCESS) {
        /* Another program can make it longer in the meantime. */
        DWORD size = 256;
        do {
            free(value);
            size *= 2;
            value = malloc(size);
            code = value == NULL ? ERROR_NOT_ENOUGH_MEMORY
                                 : RegGetValueW(found, NULL, wide_name, RRF_RT_REG_SZ, NULL, value,
                                                &size);
        } while (code == ERROR_MORE_DATA);
        RegCloseKey(found);
    }
    if (code == ERROR_SUCCESS) {
        text = text_of_wide(value);
        code = text == NULL ? ERROR_NO_UNICODE_TRANSLATION : code;
    }
    free(value);
    free(wide_name);
    if (code != ERROR_SUCCESS) {
        fail_with_value("cannot read ", key, name, code);
        return NULL;
    }
    isimud_rt_string_release(key);
    isimud_rt_string_release(name);
    return text;
}

int64_t isimud_rt_os_windows_read_number(IsimudString *key, IsimudString *name) {
    HKEY found = NULL;
    wchar_t *wide_name = NULL;
    uint64_t value = 0; /* The processor puts the lower bytes first, also for 32 bits. */
    LSTATUS code = open_value(key, name, KEY_QUERY_VALUE, 0, &found, &wide_name);
    if (code == ERROR_SUCCESS) {
        DWORD size = sizeof value, kind = REG_NONE;
        code = RegQueryValueExW(found, wide_name, NULL, &kind, NULL, NULL);
        if (code == ERROR_SUCCESS && kind != REG_DWORD && kind != REG_QWORD) {
            code = ERROR_UNSUPPORTED_TYPE;
        }
        if (code == ERROR_SUCCESS) {
            code = RegQueryValueExW(found, wide_name, NULL, NULL, (BYTE *)&value, &size);
        }
        RegCloseKey(found);
    }
    free(wide_name);
    if (code != ERROR_SUCCESS) {
        fail_with_value("cannot read ", key, name, code);
        return 0;
    }
    isimud_rt_string_release(key);
    isimud_rt_string_release(name);
    return (int64_t)value;
}

/* Writes a value of the registry and releases its key and name. */
static void write_value(IsimudString *key, IsimudString *name, DWORD kind, const void *value,
                        size_t size, LSTATUS code) {
    HKEY found = NULL;
    wchar_t *wide_name = NULL;
    if (code == ERROR_SUCCESS) {
        code = open_value(key, name, KEY_SET_VALUE, 1, &found, &wide_name);
    }
    if (code == ERROR_SUCCESS) {
        code = RegSetValueExW(found, wide_name, 0, kind, value, (DWORD)size);
        RegCloseKey(found);
    }
    free(wide_name);
    if (code != ERROR_SUCCESS) {
        fail_with_value("cannot write ", key, name, code);
        return;
    }
    isimud_rt_string_release(key);
    isimud_rt_string_release(name);
}

void isimud_rt_os_windows_write_text(IsimudString *key, IsimudString *name, IsimudString *value) {
    wchar_t *text = NULL;
    LSTATUS code = wide_text(value, &text);
    size_t size = code == ERROR_SUCCESS ? (wcslen(text) + 1) * sizeof *text : 0;
    write_value(key, name, REG_SZ, text, size, code);
    free(text);
    isimud_rt_string_release(value);
}

void isimud_rt_os_windows_write_number(IsimudString *key, IsimudString *name, int64_t value) {
    _Bool is_short = value >= 0 && value <= UINT32_MAX;
    write_value(key, name, is_short ? REG_DWORD : REG_QWORD, &value, is_short ? 4 : 8,
                ERROR_SUCCESS);
}

IsimudList *isimud_rt_os_windows_names(IsimudString *key, _Bool of_keys) {
    static const DWORD room = 16384; /* The most that the name of a value can have, and a zero. */
    IsimudList *names = &isimud_rt_empty_list;
    HKEY found = NULL;
    wchar_t *name = malloc(room * sizeof *name);
    LSTATUS code = name == NULL ? ERROR_NOT_ENOUGH_MEMORY : ERROR_SUCCESS;
    if (code == ERROR_SUCCESS) {
        code = open_key(key, of_keys ? KEY_ENUMERATE_SUB_KEYS : KEY_QUERY_VALUE, 0, &found);
    }
    if (code == ERROR_SUCCESS) {
        for (DWORD i = 0; code == ERROR_SUCCESS; i++) {
            DWORD size = room;
            code = of_keys ? RegEnumKeyExW(found, i, name, &size, NULL, NULL, NULL, NULL)
                           : RegEnumValueW(found, i, name, &size, NULL, NULL, NULL, NULL);
            if (code == ERROR_SUCCESS) {
                IsimudString *text = text_of_wide(name);
                if (text == NULL) {
                    code = ERROR_NO_UNICODE_TRANSLATION;
                } else {
                    names = add_text(names, text->bytes, text->bytes + text->length);
                    isimud_rt_string_release(text);
                }
            }
        }
        code = code == ERROR_NO_MORE_ITEMS ? ERROR_SUCCESS : code;
        RegCloseKey(found);
    }
    free(name);
    if (code != ERROR_SUCCESS) {
        isimud_rt_list_release(names);
        fail_with_value("cannot read ", key, NULL, code);
        return NULL;
    }
    isimud_rt_string_release(key);
    return names;
}

void isimud_rt_os_windows_delete_value(IsimudString *key, IsimudString *name) {
    HKEY found = NULL;
    wchar_t *wide_name = NULL;
    LSTATUS code = open_value(key, name, KEY_SET_VALUE, 0, &found, &wide_name);
    if (code == ERROR_SUCCESS) {
        code = RegDeleteValueW(found, wide_name);
        RegCloseKey(found);
    }
    free(wide_name);
    if (code != ERROR_SUCCESS && code != ERROR_FILE_NOT_FOUND) {
        fail_with_value("cannot delete ", key, name, code);
        return;
    }
    isimud_rt_string_release(key);
    isimud_rt_string_release(name);
}

void isimud_rt_os_windows_delete_key(IsimudString *key) {
    HKEY root = NULL, found = NULL;
    wchar_t *rest = NULL;
    DWORD inside = 0;
    LSTATUS code = find_root(key, &root, &rest);
    if (code == ERROR_SUCCESS && *rest == 0) {
        code = ERROR_ACCESS_DENIED;
    }
    if (code == ERROR_SUCCESS) {
        code = RegOpenKeyExW(root, rest, 0, KEY_QUERY_VALUE, &found);
    }
    if (code == ERROR_SUCCESS) {
        code = RegQueryInfoKeyW(found, NULL, NULL, NULL, &inside, NULL, NULL, NULL, NULL, NULL,
                                NULL, NULL);
        RegCloseKey(found);
    }
    if (code == ERROR_SUCCESS) {
        /* Windows itself refuses this too, but as if the user had no right to do it. */
        code = inside > 0 ? ERROR_KEY_HAS_CHILDREN : RegDeleteKeyExW(root, rest, 0, 0);
    }
    free(rest);
    if (code != ERROR_SUCCESS) {
        fail_with_value("cannot delete ", key, NULL, code);
        return;
    }
    isimud_rt_string_release(key);
}

_Bool isimud_rt_os_windows_is_administrator(void) {
    HANDLE token = NULL;
    TOKEN_ELEVATION elevation = {0};
    DWORD size = 0;
    if (OpenProcessToken(GetCurrentProcess(), TOKEN_QUERY, &token)) {
        if (!GetTokenInformation(token, TokenElevation, &elevation, sizeof elevation, &size)) {
            elevation.TokenIsElevated = 0;
        }
        CloseHandle(token);
    }
    return elevation.TokenIsElevated != 0;
}

IsimudList *isimud_rt_os_windows_drives(void) {
    IsimudList *found = &isimud_rt_empty_list;
    DWORD drives = GetLogicalDrives();
    for (int i = 0; i < 26; i++) {
        if ((drives >> i & 1) != 0) {
            const char name[] = {(char)('A' + i), ':', '/'};
            found = add_text(found, name, name + sizeof name);
        }
    }
    return found;
}

#else

/* Fails and releases what the function got. */
static void fail_without_windows(IsimudString *key, IsimudString *name, IsimudString *value) {
    IsimudString *given[] = {key, name, value};
    for (int i = 0; i < 3; i++) {
        if (given[i] != NULL) {
            isimud_rt_string_release(given[i]);
        }
    }
    failure = text_of("`std.os.windows` only works on Windows");
}

int64_t isimud_rt_os_windows_kind_of(IsimudString *key, IsimudString *name) {
    fail_without_windows(key, name, NULL);
    return 0;
}

IsimudString *isimud_rt_os_windows_read_text(IsimudString *key, IsimudString *name) {
    fail_without_windows(key, name, NULL);
    return NULL;
}

int64_t isimud_rt_os_windows_read_number(IsimudString *key, IsimudString *name) {
    fail_without_windows(key, name, NULL);
    return 0;
}

void isimud_rt_os_windows_write_text(IsimudString *key, IsimudString *name, IsimudString *value) {
    fail_without_windows(key, name, value);
}

void isimud_rt_os_windows_write_number(IsimudString *key, IsimudString *name, int64_t value) {
    (void)value;
    fail_without_windows(key, name, NULL);
}

IsimudList *isimud_rt_os_windows_names(IsimudString *key, _Bool of_keys) {
    (void)of_keys;
    fail_without_windows(key, NULL, NULL);
    return NULL;
}

void isimud_rt_os_windows_delete_value(IsimudString *key, IsimudString *name) {
    fail_without_windows(key, name, NULL);
}

void isimud_rt_os_windows_delete_key(IsimudString *key) {
    fail_without_windows(key, NULL, NULL);
}

_Bool isimud_rt_os_windows_is_administrator(void) {
    fail_without_windows(NULL, NULL, NULL);
    return 0;
}

IsimudList *isimud_rt_os_windows_drives(void) {
    fail_without_windows(NULL, NULL, NULL);
    return NULL;
}

#endif

/* The functions of `std.string`, declared in library/std/string.imud. Text is always valid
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
static const char *find_part(const char *at, const char *end, const IsimudString *part) {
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

int64_t isimud_rt_string_length(IsimudString *text) {
    int64_t count = count_characters(text->bytes, text->bytes + text->length);
    isimud_rt_string_release(text);
    return count;
}

int64_t isimud_rt_string_find(IsimudString *text, IsimudString *part) {
    const char *found = find_part(text->bytes, text->bytes + text->length, part);
    int64_t position = found == NULL ? -1 : count_characters(text->bytes, found);
    isimud_rt_string_release(text);
    isimud_rt_string_release(part);
    return position;
}

_Bool isimud_rt_string_contains(IsimudString *text, IsimudString *part) {
    return isimud_rt_string_find(text, part) >= 0;
}

/* Whether `part` is in a text at an offset. Takes over both. */
static _Bool has_at(IsimudString *text, IsimudString *part, int64_t offset) {
    _Bool has = offset >= 0 && part->length <= text->length &&
                memcmp(text->bytes + offset, part->bytes, (size_t)part->length) == 0;
    isimud_rt_string_release(text);
    isimud_rt_string_release(part);
    return has;
}

_Bool isimud_rt_string_starts_with(IsimudString *text, IsimudString *part) {
    return has_at(text, part, 0);
}

_Bool isimud_rt_string_ends_with(IsimudString *text, IsimudString *part) {
    return has_at(text, part, text->length - part->length);
}

/* A new string with a part of a text, which it takes over. */
static IsimudString *part_of(IsimudString *text, const char *start, const char *end) {
    IsimudString *part = new_string(start, end - start, end - start);
    isimud_rt_string_release(text);
    return part;
}

IsimudString *isimud_rt_string_slice(IsimudString *text, int64_t start, int64_t end) {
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

/* For `len`, an element and a part of a string. These borrow it. */
int64_t isimud_rt_string_count(const IsimudString *text) {
    return count_characters(text->bytes, text->bytes + text->length);
}

IsimudString *isimud_rt_string_part(IsimudString *text, int64_t start, int64_t end) {
    isimud_rt_string_retain(text);
    return isimud_rt_string_slice(text, start, end);
}

int64_t isimud_rt_string_code(IsimudString *text) {
    const char *at = text->bytes;
    int64_t code = text->length > 0 ? (int64_t)decode(&at, at + text->length) : -1;
    isimud_rt_string_release(text);
    return code;
}

IsimudString *isimud_rt_string_from_bytes(const char *bytes, int64_t length) {
    if (!is_utf8(bytes, length)) {
        failure = text_of("the bytes are not UTF-8 text");
        return NULL;
    }
    return new_string(bytes, length, length);
}

IsimudString *isimud_rt_string_from_code(int64_t code) {
    char bytes[4];
    if (code < 0 || code > 0x10FFFF || (code >= 0xD800 && code < 0xE000)) {
        return new_string(bytes, 0, 0);
    }
    int length = encode((uint32_t)code, bytes);
    return new_string(bytes, length, length);
}

IsimudList *isimud_rt_string_chars(IsimudString *text) {
    const char *at = text->bytes, *end = at + text->length;
    int64_t count = count_characters(at, end);
    IsimudList *chars = &isimud_rt_empty_list;
    if (count > 0) {
        chars = isimud_rt_list_reserve(chars, &CHAR_ELEMENT, count);
        uint32_t *slot = (uint32_t *)(void *)element_at(chars, 0);
        while (at < end) {
            *slot++ = decode(&at, end);
        }
        chars->length = count;
    }
    isimud_rt_string_release(text);
    return chars;
}

IsimudString *isimud_rt_string_repeat(IsimudString *text, int64_t times) {
    int64_t length = 0;
    if (times > 0 && __builtin_mul_overflow(text->length, times, &length)) {
        static const char message[] = "out of memory";
        isimud_rt_panic(message, sizeof message - 1);
    }
    IsimudString *result = new_string(text->bytes, length > 0 ? text->length : 0, length);
    while (result->length < length) {
        memcpy(result->bytes + result->length, text->bytes, (size_t)text->length);
        result->length += text->length;
    }
    isimud_rt_string_release(text);
    return result;
}

IsimudList *isimud_rt_string_split(IsimudString *text, IsimudString *separator) {
    IsimudList *parts = &isimud_rt_empty_list;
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
    isimud_rt_string_release(text);
    isimud_rt_string_release(separator);
    return parts;
}

/* An empty string with room for `count` pieces of `size` bytes and `extra` more. */
static IsimudString *string_with_room(int64_t count, int64_t size, int64_t extra) {
    if (size > 0 && count > (MAX_STRING_LENGTH - extra) / size) {
        static const char message[] = "string is too long";
        isimud_rt_panic(message, sizeof message - 1);
    }
    return new_string("", 0, count * size + extra);
}

/* Adds bytes to a string that has room for them. */
static void add_bytes(IsimudString *string, const char *bytes, int64_t length) {
    memcpy(string->bytes + string->length, bytes, (size_t)length);
    string->length += length;
}

IsimudString *isimud_rt_string_join(IsimudList *parts, IsimudString *separator) {
    int64_t length = 0;
    for (int64_t i = 0; i < parts->length; i++) {
        IsimudString *part = *(IsimudString **)element_at(parts, i);
        if (part->length > MAX_STRING_LENGTH - length) {
            static const char message[] = "string is too long";
            isimud_rt_panic(message, sizeof message - 1);
        }
        length += part->length;
    }
    /* One separator less than there are parts. */
    int64_t gaps = parts->length > 0 ? parts->length - 1 : 0;
    IsimudString *text = string_with_room(gaps, separator->length, length);
    for (int64_t i = 0; i < parts->length; i++) {
        IsimudString *part = *(IsimudString **)element_at(parts, i);
        if (i > 0) {
            add_bytes(text, separator->bytes, separator->length);
        }
        add_bytes(text, part->bytes, part->length);
    }
    isimud_rt_list_release(parts);
    isimud_rt_string_release(separator);
    return text;
}

IsimudString *isimud_rt_string_replace(IsimudString *text, IsimudString *old, IsimudString *new) {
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
    IsimudString *result = text;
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
        isimud_rt_string_release(text);
    }
    isimud_rt_string_release(old);
    isimud_rt_string_release(new);
    return result;
}

IsimudString *isimud_rt_string_trim(IsimudString *text) {
    const char *start = text->bytes;
    const char *end = start + text->length;
    trim(&start, &end);
    return part_of(text, start, end);
}

/* Letters `first`, `first + step` and so on up to `last`, whose other case is `change`
 * away. The tables are made by scripts/generate/case-table.py. They have no letter whose other
 * case takes another number of bytes, and none below 0x80. */
typedef struct {
    uint32_t first, last, step;
    int32_t change;
} LetterRange;

/* Unicode 17.0.0. */
static const LetterRange TO_LOWER[] = {
    {0xc0, 0xd6, 1, 32}, {0xd8, 0xde, 1, 32}, {0x100, 0x12e, 2, 1}, {0x132, 0x136, 2, 1},
    {0x139, 0x147, 2, 1}, {0x14a, 0x176, 2, 1}, {0x178, 0x178, 1, -121}, {0x179, 0x17d, 2, 1},
    {0x181, 0x181, 1, 210}, {0x182, 0x184, 2, 1}, {0x186, 0x186, 1, 206}, {0x187, 0x187, 1, 1},
    {0x189, 0x18a, 1, 205}, {0x18b, 0x18b, 1, 1}, {0x18e, 0x18e, 1, 79}, {0x18f, 0x18f, 1, 202},
    {0x190, 0x190, 1, 203}, {0x191, 0x191, 1, 1}, {0x193, 0x193, 1, 205}, {0x194, 0x194, 1, 207},
    {0x196, 0x196, 1, 211}, {0x197, 0x197, 1, 209}, {0x198, 0x198, 1, 1}, {0x19c, 0x19c, 1, 211},
    {0x19d, 0x19d, 1, 213}, {0x19f, 0x19f, 1, 214}, {0x1a0, 0x1a4, 2, 1}, {0x1a6, 0x1a6, 1, 218},
    {0x1a7, 0x1a7, 1, 1}, {0x1a9, 0x1a9, 1, 218}, {0x1ac, 0x1ac, 1, 1}, {0x1ae, 0x1ae, 1, 218},
    {0x1af, 0x1af, 1, 1}, {0x1b1, 0x1b2, 1, 217}, {0x1b3, 0x1b5, 2, 1}, {0x1b7, 0x1b7, 1, 219},
    {0x1b8, 0x1b8, 1, 1}, {0x1bc, 0x1bc, 1, 1}, {0x1c4, 0x1c4, 1, 2}, {0x1c5, 0x1c5, 1, 1},
    {0x1c7, 0x1c7, 1, 2}, {0x1c8, 0x1c8, 1, 1}, {0x1ca, 0x1ca, 1, 2}, {0x1cb, 0x1db, 2, 1},
    {0x1de, 0x1ee, 2, 1}, {0x1f1, 0x1f1, 1, 2}, {0x1f2, 0x1f4, 2, 1}, {0x1f6, 0x1f6, 1, -97},
    {0x1f7, 0x1f7, 1, -56}, {0x1f8, 0x21e, 2, 1}, {0x220, 0x220, 1, -130}, {0x222, 0x232, 2, 1},
    {0x23b, 0x23b, 1, 1}, {0x23d, 0x23d, 1, -163}, {0x241, 0x241, 1, 1}, {0x243, 0x243, 1, -195},
    {0x244, 0x244, 1, 69}, {0x245, 0x245, 1, 71}, {0x246, 0x24e, 2, 1}, {0x370, 0x372, 2, 1},
    {0x376, 0x376, 1, 1}, {0x37f, 0x37f, 1, 116}, {0x386, 0x386, 1, 38}, {0x388, 0x38a, 1, 37},
    {0x38c, 0x38c, 1, 64}, {0x38e, 0x38f, 1, 63}, {0x391, 0x3a1, 1, 32}, {0x3a3, 0x3ab, 1, 32},
    {0x3cf, 0x3cf, 1, 8}, {0x3d8, 0x3ee, 2, 1}, {0x3f4, 0x3f4, 1, -60}, {0x3f7, 0x3f7, 1, 1},
    {0x3f9, 0x3f9, 1, -7}, {0x3fa, 0x3fa, 1, 1}, {0x3fd, 0x3ff, 1, -130}, {0x400, 0x40f, 1, 80},
    {0x410, 0x42f, 1, 32}, {0x460, 0x480, 2, 1}, {0x48a, 0x4be, 2, 1}, {0x4c0, 0x4c0, 1, 15},
    {0x4c1, 0x4cd, 2, 1}, {0x4d0, 0x52e, 2, 1}, {0x531, 0x556, 1, 48}, {0x10a0, 0x10c5, 1, 7264},
    {0x10c7, 0x10c7, 1, 7264}, {0x10cd, 0x10cd, 1, 7264}, {0x13a0, 0x13ef, 1, 38864},
    {0x13f0, 0x13f5, 1, 8}, {0x1c89, 0x1c89, 1, 1}, {0x1c90, 0x1cba, 1, -3008},
    {0x1cbd, 0x1cbf, 1, -3008}, {0x1e00, 0x1e94, 2, 1}, {0x1ea0, 0x1efe, 2, 1},
    {0x1f08, 0x1f0f, 1, -8}, {0x1f18, 0x1f1d, 1, -8}, {0x1f28, 0x1f2f, 1, -8},
    {0x1f38, 0x1f3f, 1, -8}, {0x1f48, 0x1f4d, 1, -8}, {0x1f59, 0x1f5f, 2, -8},
    {0x1f68, 0x1f6f, 1, -8}, {0x1f88, 0x1f8f, 1, -8}, {0x1f98, 0x1f9f, 1, -8},
    {0x1fa8, 0x1faf, 1, -8}, {0x1fb8, 0x1fb9, 1, -8}, {0x1fba, 0x1fbb, 1, -74},
    {0x1fbc, 0x1fbc, 1, -9}, {0x1fc8, 0x1fcb, 1, -86}, {0x1fcc, 0x1fcc, 1, -9},
    {0x1fd8, 0x1fd9, 1, -8}, {0x1fda, 0x1fdb, 1, -100}, {0x1fe8, 0x1fe9, 1, -8},
    {0x1fea, 0x1feb, 1, -112}, {0x1fec, 0x1fec, 1, -7}, {0x1ff8, 0x1ff9, 1, -128},
    {0x1ffa, 0x1ffb, 1, -126}, {0x1ffc, 0x1ffc, 1, -9}, {0x2132, 0x2132, 1, 28},
    {0x2160, 0x216f, 1, 16}, {0x2183, 0x2183, 1, 1}, {0x24b6, 0x24cf, 1, 26},
    {0x2c00, 0x2c2f, 1, 48}, {0x2c60, 0x2c60, 1, 1}, {0x2c63, 0x2c63, 1, -3814},
    {0x2c67, 0x2c6b, 2, 1}, {0x2c72, 0x2c72, 1, 1}, {0x2c75, 0x2c75, 1, 1}, {0x2c80, 0x2ce2, 2, 1},
    {0x2ceb, 0x2ced, 2, 1}, {0x2cf2, 0x2cf2, 1, 1}, {0xa640, 0xa66c, 2, 1}, {0xa680, 0xa69a, 2, 1},
    {0xa722, 0xa72e, 2, 1}, {0xa732, 0xa76e, 2, 1}, {0xa779, 0xa77b, 2, 1},
    {0xa77d, 0xa77d, 1, -35332}, {0xa77e, 0xa786, 2, 1}, {0xa78b, 0xa78b, 1, 1},
    {0xa790, 0xa792, 2, 1}, {0xa796, 0xa7a8, 2, 1}, {0xa7b3, 0xa7b3, 1, 928},
    {0xa7b4, 0xa7c2, 2, 1}, {0xa7c4, 0xa7c4, 1, -48}, {0xa7c6, 0xa7c6, 1, -35384},
    {0xa7c7, 0xa7c9, 2, 1}, {0xa7cc, 0xa7da, 2, 1}, {0xa7f5, 0xa7f5, 1, 1}, {0xff21, 0xff3a, 1, 32},
    {0x10400, 0x10427, 1, 40}, {0x104b0, 0x104d3, 1, 40}, {0x10570, 0x1057a, 1, 39},
    {0x1057c, 0x1058a, 1, 39}, {0x1058c, 0x10592, 1, 39}, {0x10594, 0x10595, 1, 39},
    {0x10c80, 0x10cb2, 1, 64}, {0x10d50, 0x10d65, 1, 32}, {0x118a0, 0x118bf, 1, 32},
    {0x16e40, 0x16e5f, 1, 32}, {0x16ea0, 0x16eb8, 1, 27}, {0x1e900, 0x1e921, 1, 34},
};
static const LetterRange TO_UPPER[] = {
    {0xb5, 0xb5, 1, 743}, {0xe0, 0xf6, 1, -32}, {0xf8, 0xfe, 1, -32}, {0xff, 0xff, 1, 121},
    {0x101, 0x12f, 2, -1}, {0x133, 0x137, 2, -1}, {0x13a, 0x148, 2, -1}, {0x14b, 0x177, 2, -1},
    {0x17a, 0x17e, 2, -1}, {0x180, 0x180, 1, 195}, {0x183, 0x185, 2, -1}, {0x188, 0x188, 1, -1},
    {0x18c, 0x18c, 1, -1}, {0x192, 0x192, 1, -1}, {0x195, 0x195, 1, 97}, {0x199, 0x199, 1, -1},
    {0x19a, 0x19a, 1, 163}, {0x19e, 0x19e, 1, 130}, {0x1a1, 0x1a5, 2, -1}, {0x1a8, 0x1a8, 1, -1},
    {0x1ad, 0x1ad, 1, -1}, {0x1b0, 0x1b0, 1, -1}, {0x1b4, 0x1b6, 2, -1}, {0x1b9, 0x1b9, 1, -1},
    {0x1bd, 0x1bd, 1, -1}, {0x1bf, 0x1bf, 1, 56}, {0x1c5, 0x1c5, 1, -1}, {0x1c6, 0x1c6, 1, -2},
    {0x1c8, 0x1c8, 1, -1}, {0x1c9, 0x1c9, 1, -2}, {0x1cb, 0x1cb, 1, -1}, {0x1cc, 0x1cc, 1, -2},
    {0x1ce, 0x1dc, 2, -1}, {0x1dd, 0x1dd, 1, -79}, {0x1df, 0x1ef, 2, -1}, {0x1f2, 0x1f2, 1, -1},
    {0x1f3, 0x1f3, 1, -2}, {0x1f5, 0x1f5, 1, -1}, {0x1f9, 0x21f, 2, -1}, {0x223, 0x233, 2, -1},
    {0x23c, 0x23c, 1, -1}, {0x242, 0x242, 1, -1}, {0x247, 0x24f, 2, -1}, {0x253, 0x253, 1, -210},
    {0x254, 0x254, 1, -206}, {0x256, 0x257, 1, -205}, {0x259, 0x259, 1, -202},
    {0x25b, 0x25b, 1, -203}, {0x260, 0x260, 1, -205}, {0x263, 0x263, 1, -207},
    {0x268, 0x268, 1, -209}, {0x269, 0x269, 1, -211}, {0x26f, 0x26f, 1, -211},
    {0x272, 0x272, 1, -213}, {0x275, 0x275, 1, -214}, {0x280, 0x280, 1, -218},
    {0x283, 0x283, 1, -218}, {0x288, 0x288, 1, -218}, {0x289, 0x289, 1, -69},
    {0x28a, 0x28b, 1, -217}, {0x28c, 0x28c, 1, -71}, {0x292, 0x292, 1, -219}, {0x345, 0x345, 1, 84},
    {0x371, 0x373, 2, -1}, {0x377, 0x377, 1, -1}, {0x37b, 0x37d, 1, 130}, {0x3ac, 0x3ac, 1, -38},
    {0x3ad, 0x3af, 1, -37}, {0x3b1, 0x3c1, 1, -32}, {0x3c2, 0x3c2, 1, -31}, {0x3c3, 0x3cb, 1, -32},
    {0x3cc, 0x3cc, 1, -64}, {0x3cd, 0x3ce, 1, -63}, {0x3d0, 0x3d0, 1, -62}, {0x3d1, 0x3d1, 1, -57},
    {0x3d5, 0x3d5, 1, -47}, {0x3d6, 0x3d6, 1, -54}, {0x3d7, 0x3d7, 1, -8}, {0x3d9, 0x3ef, 2, -1},
    {0x3f0, 0x3f0, 1, -86}, {0x3f1, 0x3f1, 1, -80}, {0x3f2, 0x3f2, 1, 7}, {0x3f3, 0x3f3, 1, -116},
    {0x3f5, 0x3f5, 1, -96}, {0x3f8, 0x3f8, 1, -1}, {0x3fb, 0x3fb, 1, -1}, {0x430, 0x44f, 1, -32},
    {0x450, 0x45f, 1, -80}, {0x461, 0x481, 2, -1}, {0x48b, 0x4bf, 2, -1}, {0x4c2, 0x4ce, 2, -1},
    {0x4cf, 0x4cf, 1, -15}, {0x4d1, 0x52f, 2, -1}, {0x561, 0x586, 1, -48},
    {0x10d0, 0x10fa, 1, 3008}, {0x10fd, 0x10ff, 1, 3008}, {0x13f8, 0x13fd, 1, -8},
    {0x1c88, 0x1c88, 1, 35266}, {0x1c8a, 0x1c8a, 1, -1}, {0x1d79, 0x1d79, 1, 35332},
    {0x1d7d, 0x1d7d, 1, 3814}, {0x1d8e, 0x1d8e, 1, 35384}, {0x1e01, 0x1e95, 2, -1},
    {0x1e9b, 0x1e9b, 1, -59}, {0x1ea1, 0x1eff, 2, -1}, {0x1f00, 0x1f07, 1, 8},
    {0x1f10, 0x1f15, 1, 8}, {0x1f20, 0x1f27, 1, 8}, {0x1f30, 0x1f37, 1, 8}, {0x1f40, 0x1f45, 1, 8},
    {0x1f51, 0x1f57, 2, 8}, {0x1f60, 0x1f67, 1, 8}, {0x1f70, 0x1f71, 1, 74},
    {0x1f72, 0x1f75, 1, 86}, {0x1f76, 0x1f77, 1, 100}, {0x1f78, 0x1f79, 1, 128},
    {0x1f7a, 0x1f7b, 1, 112}, {0x1f7c, 0x1f7d, 1, 126}, {0x1fb0, 0x1fb1, 1, 8},
    {0x1fd0, 0x1fd1, 1, 8}, {0x1fe0, 0x1fe1, 1, 8}, {0x1fe5, 0x1fe5, 1, 7},
    {0x214e, 0x214e, 1, -28}, {0x2170, 0x217f, 1, -16}, {0x2184, 0x2184, 1, -1},
    {0x24d0, 0x24e9, 1, -26}, {0x2c30, 0x2c5f, 1, -48}, {0x2c61, 0x2c61, 1, -1},
    {0x2c68, 0x2c6c, 2, -1}, {0x2c73, 0x2c73, 1, -1}, {0x2c76, 0x2c76, 1, -1},
    {0x2c81, 0x2ce3, 2, -1}, {0x2cec, 0x2cee, 2, -1}, {0x2cf3, 0x2cf3, 1, -1},
    {0x2d00, 0x2d25, 1, -7264}, {0x2d27, 0x2d27, 1, -7264}, {0x2d2d, 0x2d2d, 1, -7264},
    {0xa641, 0xa66d, 2, -1}, {0xa681, 0xa69b, 2, -1}, {0xa723, 0xa72f, 2, -1},
    {0xa733, 0xa76f, 2, -1}, {0xa77a, 0xa77c, 2, -1}, {0xa77f, 0xa787, 2, -1},
    {0xa78c, 0xa78c, 1, -1}, {0xa791, 0xa793, 2, -1}, {0xa794, 0xa794, 1, 48},
    {0xa797, 0xa7a9, 2, -1}, {0xa7b5, 0xa7c3, 2, -1}, {0xa7c8, 0xa7ca, 2, -1},
    {0xa7cd, 0xa7db, 2, -1}, {0xa7f6, 0xa7f6, 1, -1}, {0xab53, 0xab53, 1, -928},
    {0xab70, 0xabbf, 1, -38864}, {0xff41, 0xff5a, 1, -32}, {0x10428, 0x1044f, 1, -40},
    {0x104d8, 0x104fb, 1, -40}, {0x10597, 0x105a1, 1, -39}, {0x105a3, 0x105b1, 1, -39},
    {0x105b3, 0x105b9, 1, -39}, {0x105bb, 0x105bc, 1, -39}, {0x10cc0, 0x10cf2, 1, -64},
    {0x10d70, 0x10d85, 1, -32}, {0x118c0, 0x118df, 1, -32}, {0x16e60, 0x16e7f, 1, -32},
    {0x16ebb, 0x16ed3, 1, -27}, {0x1e922, 0x1e943, 1, -34},
};

static uint32_t map_letter(uint32_t letter, const LetterRange *table, size_t size) {
    size_t low = 0;
    while (low < size) {
        size_t middle = low + (size - low) / 2;
        const LetterRange *range = &table[middle];
        if (letter < range->first) {
            size = middle;
        } else if (letter > range->last) {
            low = middle + 1;
        } else if ((letter - range->first) % range->step == 0) {
            return letter + (uint32_t)range->change;
        } else {
            break;
        }
    }
    return letter;
}

/* `ascii` is the first of the 26 ASCII letters to change. */
static IsimudString *map_letters(IsimudString *text, char ascii, const LetterRange *table,
                               size_t size) {
    IsimudString *result = part_of(text, text->bytes, text->bytes + text->length);
    unsigned char *at = (unsigned char *)result->bytes;
    unsigned char *end = at + result->length;
    while (at < end) {
        if (*at < 0x80) {
            if (*at >= ascii && *at < ascii + 26) {
                *at ^= 0x20;
            }
            at++;
            continue;
        }
        int more = *at >= 0xf0 ? 3 : *at >= 0xe0 ? 2 : 1;
        uint32_t letter = *at & (0x3fu >> more);
        for (int i = 1; i <= more; i++) {
            letter = letter << 6 | (at[i] & 0x3fu);
        }
        uint32_t other = map_letter(letter, table, size);
        if (other != letter) {
            for (int i = more; i > 0; i--) {
                at[i] = (unsigned char)(0x80 | (other & 0x3f));
                other >>= 6;
            }
            /* As many ones at the top as there are bytes, and then a zero. */
            *at = (unsigned char)((0xff00u >> (more + 1) & 0xffu) | other);
        }
        at += more + 1;
    }
    return result;
}

IsimudString *isimud_rt_string_upper(IsimudString *text) {
    return map_letters(text, 'a', TO_UPPER, sizeof TO_UPPER / sizeof *TO_UPPER);
}

IsimudString *isimud_rt_string_lower(IsimudString *text) {
    return map_letters(text, 'A', TO_LOWER, sizeof TO_LOWER / sizeof *TO_LOWER);
}

/* The functions of `std.time`, declared in library/std/time.imud. */

double isimud_rt_time_now(void) {
    struct timespec now;
    timespec_get(&now, TIME_UTC);
    return (double)now.tv_sec + (double)now.tv_nsec / 1e9;
}

double isimud_rt_time_monotonic(void) {
#ifdef _WIN32
    LARGE_INTEGER ticks, each_second;
    QueryPerformanceCounter(&ticks);
    QueryPerformanceFrequency(&each_second);
    return (double)ticks.QuadPart / (double)each_second.QuadPart;
#else
    struct timespec now;
    clock_gettime(CLOCK_MONOTONIC, &now);
    return (double)now.tv_sec + (double)now.tv_nsec / 1e9;
#endif
}

void isimud_rt_time_sleep(double seconds) {
    /* What the program wrote so far should not wait too. */
    fflush(stdout);
    /* A signal, or a limit of the system, can end the wait too early. */
    double end = isimud_rt_time_monotonic() + seconds;
    double rest;
    while ((rest = end - isimud_rt_time_monotonic()) > 0) {
        double most = rest < 1e6 ? rest : 1e6;
#ifdef _WIN32
        Sleep((DWORD)ceil(most * 1000));
#else
        struct timespec wait = {(time_t)most, (long)((most - floor(most)) * 1e9)};
        nanosleep(&wait, NULL);
#endif
    }
}

int64_t isimud_rt_time_local_offset(int64_t seconds) {
#ifdef _WIN32
    /* Windows counts from 1601, in steps of 100 nanoseconds. */
    const int64_t start = 11644473600, second = 10000000;
    if (seconds < -start || seconds > INT64_MAX / second - start) {
        return 0;
    }
    ULARGE_INTEGER moment = {.QuadPart = (ULONGLONG)((seconds + start) * second)};
    FILETIME utc_file = {moment.LowPart, moment.HighPart}, local_file;
    SYSTEMTIME utc, local;
    if (!FileTimeToSystemTime(&utc_file, &utc) ||
        !SystemTimeToTzSpecificLocalTime(NULL, &utc, &local) ||
        !SystemTimeToFileTime(&local, &local_file)) {
        return 0;
    }
    ULARGE_INTEGER moved = {.LowPart = local_file.dwLowDateTime,
                            .HighPart = local_file.dwHighDateTime};
    return ((int64_t)moved.QuadPart - (int64_t)moment.QuadPart) / second;
#else
    time_t moment = (time_t)seconds;
    struct tm local;
    return localtime_r(&moment, &local) != NULL ? (int64_t)local.tm_gmtoff : 0;
#endif
}

/* The functions of `std.random`, declared in library/std/random.imud. The numbers come from
 * xoshiro256**, by Blackman and Vigna. */

static PER_THREAD uint64_t random_state[4];
static PER_THREAD _Bool has_random_state = 0;

void isimud_rt_random_seed(int64_t number) {
    uint64_t at = (uint64_t)number;
    for (int i = 0; i < 4; i++) {
        at += 0x9e3779b97f4a7c15u;
        random_state[i] = mix(at);
    }
    has_random_state = 1;
}

static uint64_t next_random(void) {
    uint64_t *state = random_state;
    if (!has_random_state) {
        /* Only zeros would give zeros forever. */
        do {
            system_random(random_state, sizeof random_state);
        } while ((state[0] | state[1] | state[2] | state[3]) == 0);
        has_random_state = 1;
    }
    uint64_t result = rotate(state[1] * 5, 7) * 9;
    uint64_t moved = state[1] << 17;
    state[2] ^= state[0];
    state[3] ^= state[1];
    state[1] ^= state[2];
    state[0] ^= state[3];
    state[2] ^= moved;
    state[3] = rotate(state[3], 45);
    return result;
}

double isimud_rt_random_fraction(void) {
    return (double)(next_random() >> 11) * 0x1p-53;
}

int64_t isimud_rt_random_between(int64_t low, int64_t high) {
    if (low > high) {
        int64_t larger = low;
        low = high;
        high = larger;
    }
    uint64_t last = (uint64_t)high - (uint64_t)low;
    uint64_t found = next_random();
    if (last != UINT64_MAX) {
        /* Without the numbers at the end that would make some results more likely. */
        uint64_t count = last + 1;
        uint64_t extra = (UINT64_MAX % count + 1) % count;
        while (found > UINT64_MAX - extra) {
            found = next_random();
        }
        found %= count;
    }
    return (int64_t)((uint64_t)low + found);
}

IsimudString *isimud_rt_random_secret(int64_t size) {
    IsimudString *text = new_string("", 0, size * 2);
    unsigned char bytes[64];
    for (int64_t i = 0; i < size; i++) {
        if (i % 64 == 0) {
            system_random(bytes, sizeof bytes);
        }
        text->bytes[text->length++] = "0123456789abcdef"[bytes[i % 64] >> 4];
        text->bytes[text->length++] = "0123456789abcdef"[bytes[i % 64] & 15];
    }
    return text;
}

/* The lowest address a function's frame may reach. Every function checks it on entry. */
PER_THREAD char *isimud_rt_stack_limit = NULL;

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

/* What the program was started with. */
static int argument_count = 0;
#ifdef _WIN32
static wchar_t **arguments = NULL;
#else
static char **arguments = NULL;
#endif

/* The arguments of the program, without its own name. */
IsimudList *isimud_rt_env_args(void) {
    IsimudList *list = &isimud_rt_empty_list;
    for (int i = 1; i < argument_count; i++) {
#ifdef _WIN32
        int size = WideCharToMultiByte(CP_UTF8, WC_ERR_INVALID_CHARS, arguments[i], -1, NULL, 0,
                                       NULL, NULL);
        char *text = size > 0 ? malloc((size_t)size) : NULL;
        if (size > 0 && text == NULL) {
            static const char message[] = "out of memory";
            isimud_rt_panic(message, sizeof message - 1);
        }
        _Bool is_text = size > 0 && WideCharToMultiByte(CP_UTF8, WC_ERR_INVALID_CHARS, arguments[i],
                                                        -1, text, size, NULL, NULL) == size;
#else
        char *text = arguments[i];
        _Bool is_text = is_utf8(text, (int64_t)strlen(text));
#endif
        if (!is_text) {
            char message[64];
            int length = snprintf(message, sizeof message, "argument %d is not UTF-8 text", i);
            isimud_rt_panic(message, length);
        }
        list = add_text(list, text, text + strlen(text));
#ifdef _WIN32
        free(text);
#endif
    }
    return list;
}

/* How much stack is left for the functions of this file and of the C library. */
enum { STACK_RESERVE = 128 << 10 };

#ifdef ISIMUD_RT_THREADS

/* Threads. Each has its own objects and counts references to them without waiting. A value
 * goes to another thread as a parcel: nobody else has a reference to any part of it. What had
 * a single reference moves there as it is, and the rest is copied. */

/* The tracked objects of a parcel, which are in no thread's own ring. */
typedef struct {
    IsimudLinks links;
    int64_t count;
} Ring;

/* What was copied for the parcel being made and where the copy is. It keeps a reference to
 * the original, so that its address stays its own. */
typedef struct {
    void *from;
    void *to;
    _Bool is_string;
} Moved;

static PER_THREAD Moved *moved = NULL;
static PER_THREAD int64_t moved_count = 0;
static PER_THREAD int64_t moved_room = 0;
/* Lists whose elements still have to move. */
static PER_THREAD IsimudList **unmoved = NULL;
static PER_THREAD int64_t unmoved_count = 0;
static PER_THREAD int64_t unmoved_room = 0;
static PER_THREAD Ring *parcel = NULL;

/* Where something is among what was moved, or would be. There is room. */
static Moved *moved_place(const void *from) {
    uint64_t mask = (uint64_t)moved_room - 1;
    uint64_t at = ((uint64_t)(uintptr_t)from >> 4) * UINT64_C(0x9E3779B97F4A7C15);
    at ^= at >> 32;
    while (moved[at & mask].from != NULL && moved[at & mask].from != from) {
        at++;
    }
    return &moved[at & mask];
}

/* The copy of something, or NULL if there is none. */
static void *copy_of(const void *from) {
    return moved_count == 0 ? NULL : moved_place(from)->to;
}

static void remember_copy(void *from, void *to, _Bool is_string) {
    if (moved_count * 2 >= moved_room) {
        Moved *old = moved;
        int64_t old_room = moved_room;
        moved_room = old_room == 0 ? 64 : old_room * 2;
        moved = needs(calloc((size_t)moved_room, sizeof *moved));
        for (int64_t i = 0; i < old_room; i++) {
            if (old[i].from != NULL) {
                *moved_place(old[i].from) = old[i];
            }
        }
        free(old);
    }
    *moved_place(from) = (Moved){from, to, is_string};
    moved_count++;
}

/* These replace the reference in a slot by one that belongs to the parcel alone. */

void isimud_rt_string_move(IsimudString **slot) {
    IsimudString *string = *slot;
    if (string == NULL || string->references <= 1) {
        /* Nobody writes to a literal, which has a negative count. */
        return;
    }
    IsimudString *copy = copy_of(string);
    if (copy != NULL) {
        isimud_rt_string_retain(copy);
        string->references--;
    } else {
        copy = new_string(string->bytes, string->length, string->length);
        remember_copy(string, copy, 1);
    }
    *slot = copy;
}

void isimud_rt_list_move(IsimudList **slot) {
    IsimudList *list = *slot;
    if (list == NULL || list->references < 0) {
        return;
    }
    const IsimudElement *element = list->element;
    if (list->references == 1) {
        if (element->is_tracked) {
            untrack(list);
        }
    } else {
        IsimudList *copy = copy_of(list);
        if (copy != NULL) {
            copy->references++;
            list->references--;
            *slot = copy;
            return;
        }
        if (list->length == 0) {
            list->references--;
            *slot = &isimud_rt_empty_list;
            return;
        }
        /* Both functions release the original, but the table keeps a reference. */
        list->references++;
        /* Only maps have values after their keys. */
        copy = element->value_offset > 0 ? remake_map(list, element, list->u.capacity)
                                         : copy_list(list, element, list->length);
        remember_copy(list, copy, 0);
        *slot = list = copy;
    }
    if (element->is_tracked) {
        add_to_ring(&parcel->links, list);
        parcel->count++;
    }
    if (element->move != NULL) {
        if (unmoved_count == unmoved_room) {
            unmoved_room = unmoved_room == 0 ? 64 : unmoved_room * 2;
            unmoved = needs(realloc(unmoved, (size_t)unmoved_room * sizeof *unmoved));
        }
        unmoved[unmoved_count++] = list;
    }
}

/* In place of the above for the fields of an object that cannot. */
_Noreturn void isimud_rt_cannot_move(void) {
    static const char message[] =
        "an object whose class has `drop` cannot go to another thread";
    isimud_rt_panic(message, sizeof message - 1);
}

/* Makes a parcel of the value in a slot, with `ring` for its tracked objects. */
static void pack(char *slot, void (*move)(char *), Ring *ring) {
    ring->links.next = ring->links.previous = &ring->links;
    ring->count = 0;
    if (move == NULL) {
        return;
    }
    parcel = ring;
    move(slot);
    while (unmoved_count > 0) {
        IsimudList *list = unmoved[--unmoved_count];
        for (int64_t i = 0; i < list->length; i++) {
            list->element->move(element_at(list, i));
        }
    }
    parcel = NULL;
    Moved *copies = moved;
    int64_t room = moved_room;
    moved = NULL;
    moved_count = moved_room = 0;
    for (int64_t i = 0; i < room; i++) {
        if (copies[i].from != NULL && copies[i].is_string) {
            isimud_rt_string_release(copies[i].from);
        } else if (copies[i].from != NULL) {
            isimud_rt_list_release(copies[i].from);
        }
    }
    free(copies);
    free(unmoved);
    unmoved = NULL;
    unmoved_room = 0;
}

/* Makes the tracked objects of a parcel those of this thread, which now has its value. */
static void adopt(Ring *ring) {
    if (ring->count == 0) {
        return;
    }
    start_ring(&tracked);
    IsimudLinks *first = ring->links.next, *last = ring->links.previous;
    first->previous = tracked.previous;
    tracked.previous->next = first;
    last->next = &tracked;
    tracked.previous = last;
    tracked_count += ring->count;
    ring->links.next = ring->links.previous = &ring->links;
    ring->count = 0;
}

static void move_error(char *slot) {
    isimud_rt_list_move((IsimudList **)(void *)slot);
}

enum HandleKind { HANDLE_TASK, HANDLE_SHARED, HANDLE_CHANNEL };

/* A value on its way through a channel. */
typedef struct Item {
    struct Item *next;
    Ring ring;
    _Alignas(16) char value[];
} Item;

/* What a `Task`, `Shared` or `Channel` refers to. Threads share it, so its count is atomic,
 * and `state_mutex` guards the rest. */
typedef struct {
    int64_t references;
    int64_t kind;
    /* Of the value. NULL for the task of a function without a result. */
    const IsimudElement *element;
    /* How many threads wait for a change, and how many times those before were told. */
    int64_t waiters;
    uint64_t changes;
    Condition changed;
    /* Whether a thread uses the value, without holding the mutex, and which. */
    _Bool is_locked;
    const char *owner;
    /* Of the value or error. */
    Ring ring;

    /* Only for tasks. */
    _Bool is_done;
    _Bool was_awaited;
    IsimudList *error;
    const char *place;
    int64_t place_length;

    /* Only for channels. */
    Item *first;
    Item *last;
    int64_t count;
    int64_t capacity;
    _Bool is_closed;

    _Alignas(16) char value[];
} IsimudHandle;

static Mutex state_mutex = NEW_MUTEX;
/* How many threads do not wait for another one. In a library nobody counts those that call
 * it, so there it never gets to zero. */
static int64_t running = INT64_MAX / 2;
/* How many tasks have not ended. */
static int64_t task_count = 0;
/* What the program waits for at its end. */
static IsimudHandle all_tasks = {.references = 1, .changed = NEW_CONDITION};
/* Its address tells the threads apart. */
static PER_THREAD char this_thread;

static _Noreturn void deadlock(void) {
    static const char message[] = "deadlock: every thread waits for another one";
    isimud_rt_panic(message, sizeof message - 1);
}

/* Waits until `wake` is called for the same handle. The mutex is held. */
static void wait_for(IsimudHandle *handle) {
    uint64_t before = handle->changes;
    handle->waiters++;
    if (--running == 0) {
        deadlock();
    }
    while (handle->changes == before) {
#ifdef _WIN32
        SleepConditionVariableSRW(&handle->changed, &state_mutex, INFINITE, 0);
#else
        pthread_cond_wait(&handle->changed, &state_mutex);
#endif
    }
}

/* Wakes all that wait for a handle. They count as running from here on, though they may only
 * start later. The mutex is held. */
static void wake(IsimudHandle *handle) {
    if (handle->waiters > 0) {
        running += handle->waiters;
        handle->waiters = 0;
        handle->changes++;
#ifdef _WIN32
        WakeAllConditionVariable(&handle->changed);
#else
        pthread_cond_broadcast(&handle->changed);
#endif
    }
}

static IsimudHandle *new_handle(enum HandleKind kind, const IsimudElement *element, int64_t size) {
    IsimudHandle *handle = needs(calloc(1, sizeof *handle + (size_t)size));
    COUNT_OBJECT(1);
    handle->references = 1;
    handle->kind = kind;
    handle->element = element;
    handle->ring.links.next = handle->ring.links.previous = &handle->ring.links;
#ifdef _WIN32
    InitializeConditionVariable(&handle->changed);
#else
    if (pthread_cond_init(&handle->changed, NULL) != 0) {
        needs(NULL);
    }
#endif
    return handle;
}

void isimud_rt_handle_retain(IsimudHandle *handle) {
    if (handle != NULL) {
        __atomic_fetch_add(&handle->references, 1, __ATOMIC_RELAXED);
    }
}

static void release_value(const IsimudElement *element, char *value) {
    if (element != NULL && element->release != NULL) {
        element->release(value);
    }
}

/* Accepts NULL, like for strings. The collector of objects looks at none of what is in here,
 * so an object that leads back to itself through a handle is never freed. */
void isimud_rt_handle_release(IsimudHandle *handle) {
    if (handle == NULL || visit != NULL ||
        __atomic_sub_fetch(&handle->references, 1, __ATOMIC_ACQ_REL) > 0) {
        return;
    }
    adopt(&handle->ring);
    if (handle->error != NULL) {
        if (!handle->was_awaited) {
            /* Nobody else would ever tell. */
            isimud_rt_raised(handle->place, handle->place_length);
            isimud_rt_unhandled(handle->error);
        }
        isimud_rt_list_release(handle->error);
    } else if (handle->kind != HANDLE_CHANNEL) {
        release_value(handle->element, handle->value);
    }
    while (handle->first != NULL) {
        Item *item = handle->first;
        handle->first = item->next;
        adopt(&item->ring);
        release_value(handle->element, item->value);
        free(item);
    }
#ifndef _WIN32
    pthread_cond_destroy(&handle->changed);
#endif
    COUNT_OBJECT(-1);
    free(handle);
}

/* A handle belongs to no thread. */
void isimud_rt_handle_move(IsimudHandle **slot) {
    (void)slot;
}

static int64_t size_of_value(const IsimudHandle *handle) {
    return handle->element == NULL ? 0 : handle->element->size;
}

/* Lets this thread alone use the value of a handle. The mutex is held. */
static void take_value(IsimudHandle *handle) {
    if (handle->is_locked && handle->owner == &this_thread) {
        static const char message[] =
            "the `lock` around this already has the value, so use its variable";
        isimud_rt_panic(message, sizeof message - 1);
    }
    while (handle->is_locked) {
        wait_for(handle);
    }
    handle->is_locked = 1;
    handle->owner = &this_thread;
}

static void give_value_back(IsimudHandle *handle) {
    LOCK(state_mutex);
    handle->is_locked = 0;
    handle->owner = NULL;
    wake(handle);
    UNLOCK(state_mutex);
}

/* Copies a value that this thread alone can use. Everything in it has a second reference
 * meanwhile, so nothing moves out of it. */
static void copy_value(const IsimudElement *element, const char *from, char *into, Ring *ring) {
    memcpy(into, from, (size_t)element->size);
    if (element->retain != NULL) {
        element->retain(into);
    }
    pack(into, element->move, ring);
}

/* Tasks. */

typedef struct {
    IsimudHandle *task;
    /* Calls the function with its arguments, which it takes over, and leaves the result where
     * the second part says. Returns the error. */
    IsimudList *(*run)(char *arguments, char *result);
    Ring ring;
    _Alignas(16) char arguments[];
} Start;

/* As much as the main thread has on most systems. Only what is used takes memory. */
enum { THREAD_STACK = 8 << 20 };

static void run_task(Start *start) {
    /* The address of a variable could be elsewhere, when a sanitizer looks at the program. */
    const char *here = __builtin_frame_address(0);
#ifdef _WIN32
    size_t available = available_stack(here);
#else
    /* The system keeps the variables of the thread in there too. */
    size_t available = THREAD_STACK - STACK_RESERVE;
#endif
    isimud_rt_stack_limit = (char *)((uintptr_t)here - (available - STACK_RESERVE));

    IsimudHandle *task = start->task;
    adopt(&start->ring);
    IsimudList *error = start->run(start->arguments, task->value);
    free(start);
    if (error != NULL) {
        task->place = raised_at;
        task->place_length = raised_at_length;
        pack((char *)&error, move_error, &task->ring);
    } else if (task->element != NULL) {
        pack(task->value, task->element->move, &task->ring);
    }
    /* What is left here belongs to nobody. */
    while (collect()) {
    }

    LOCK(state_mutex);
    task->error = error;
    task->is_done = 1;
    wake(task);
    UNLOCK(state_mutex);
    isimud_rt_handle_release(task);
    for (int i = 0; i < SPARE_SIZES; i++) {
        for (void *spare; (spare = take_spare(i * 16)) != NULL;) {
            free(spare);
        }
    }

    LOCK(state_mutex);
    if (--task_count == 0) {
        wake(&all_tasks);
    }
    if (--running == 0) {
        deadlock();
    }
    UNLOCK(state_mutex);
}

#ifdef _WIN32
static unsigned __stdcall thread_main(void *start) {
    run_task(start);
    return 0;
}
#else
static void *thread_main(void *start) {
    run_task(start);
    return NULL;
}
#endif

static _Bool start_thread(Start *start) {
#ifdef _WIN32
    uintptr_t thread = _beginthreadex(NULL, THREAD_STACK, thread_main, start,
                                      STACK_SIZE_PARAM_IS_A_RESERVATION, NULL);
    if (thread == 0) {
        return 0;
    }
    CloseHandle((HANDLE)thread);
    return 1;
#else
    pthread_attr_t attributes;
    if (pthread_attr_init(&attributes) != 0) {
        return 0;
    }
    pthread_t thread;
    _Bool is_started = pthread_attr_setstacksize(&attributes, THREAD_STACK) == 0 &&
                       pthread_attr_setdetachstate(&attributes, PTHREAD_CREATE_DETACHED) == 0 &&
                       pthread_create(&thread, &attributes, thread_main, start) == 0;
    pthread_attr_destroy(&attributes);
    return is_started;
#endif
}

/* Runs a function in a new thread. Takes over the arguments, whose `size` bytes it copies. */
IsimudHandle *isimud_rt_task_start(const char *arguments, int64_t size, void (*move)(char *),
                               IsimudList *(*run)(char *, char *), const IsimudElement *element) {
    IsimudHandle *task = new_handle(HANDLE_TASK, element, element == NULL ? 0 : element->size);
    task->references = 2;
    Start *start = needs(malloc(sizeof *start + (size_t)size));
    start->task = task;
    start->run = run;
    if (size > 0) {
        memcpy(start->arguments, arguments, (size_t)size);
    }
    pack(start->arguments, move, &start->ring);
    LOCK(state_mutex);
    task_count++;
    running++;
    UNLOCK(state_mutex);
    if (!start_thread(start)) {
        static const char message[] = "cannot start another thread";
        isimud_rt_panic(message, sizeof message - 1);
    }
    return task;
}

/* Waits for a task, and leaves its result in `into` or returns its error. */
IsimudList *isimud_rt_task_await(IsimudHandle *task, char *into) {
    LOCK(state_mutex);
    while (!task->is_done) {
        wait_for(task);
    }
    task->was_awaited = 1;
    take_value(task);
    UNLOCK(state_mutex);
    isimud_rt_raised(task->place, task->place_length);
    IsimudList *error = task->error;
    size_t size = (size_t)size_of_value(task);
    if (__atomic_load_n(&task->references, __ATOMIC_ACQUIRE) == 1) {
        /* Nobody else can ask for it again. */
        adopt(&task->ring);
        if (error == NULL && size > 0) {
            memcpy(into, task->value, size);
            memset(task->value, 0, size);
        }
        task->error = NULL;
    } else {
        Ring ring = {{NULL, NULL}, 0};
        if (error != NULL) {
            isimud_rt_list_retain(error);
            pack((char *)&error, move_error, &ring);
        } else if (size > 0) {
            copy_value(task->element, task->value, into, &ring);
        }
        adopt(&ring);
    }
    give_value_back(task);
    isimud_rt_handle_release(task);
    return error;
}

/* Waits for all tasks, at the end of the program. */
void isimud_rt_task_finish(void) {
    LOCK(state_mutex);
    while (task_count > 0) {
        wait_for(&all_tasks);
    }
    UNLOCK(state_mutex);
}

/* `Shared`. Its value is always a parcel, but for the time that a `lock` has it. */

IsimudHandle *isimud_rt_shared_new(const char *value, const IsimudElement *element) {
    IsimudHandle *shared = new_handle(HANDLE_SHARED, element, element->size);
    memcpy(shared->value, value, (size_t)element->size);
    pack(shared->value, element->move, &shared->ring);
    return shared;
}

void isimud_rt_shared_get(IsimudHandle *shared, char *into) {
    Ring ring;
    LOCK(state_mutex);
    take_value(shared);
    UNLOCK(state_mutex);
    copy_value(shared->element, shared->value, into, &ring);
    give_value_back(shared);
    adopt(&ring);
    isimud_rt_handle_release(shared);
}

/* Takes the value out until `isimud_rt_shared_unlock`. */
void isimud_rt_shared_lock(IsimudHandle *shared, char *into) {
    LOCK(state_mutex);
    take_value(shared);
    UNLOCK(state_mutex);
    memcpy(into, shared->value, (size_t)shared->element->size);
    memset(shared->value, 0, (size_t)shared->element->size);
    adopt(&shared->ring);
    isimud_rt_handle_release(shared);
}

void isimud_rt_shared_unlock(IsimudHandle *shared, const char *value) {
    memcpy(shared->value, value, (size_t)shared->element->size);
    pack(shared->value, shared->element->move, &shared->ring);
    give_value_back(shared);
    isimud_rt_handle_release(shared);
}

void isimud_rt_shared_set(IsimudHandle *shared, const char *value) {
    const IsimudElement *element = shared->element;
    char *old = needs(malloc((size_t)element->size));
    isimud_rt_handle_retain(shared);
    isimud_rt_shared_lock(shared, old);
    isimud_rt_shared_unlock(shared, value);
    release_value(element, old);
    free(old);
}

/* Channels. `capacity` is how many values can wait in one, or -1 without a limit. */

IsimudHandle *isimud_rt_channel_new(int64_t capacity, const IsimudElement *element) {
    if (capacity == 0 || capacity < -1) {
        static const char message[] = "a channel needs room for at least one value";
        isimud_rt_panic(message, sizeof message - 1);
    }
    IsimudHandle *channel = new_handle(HANDLE_CHANNEL, element, 0);
    channel->capacity = capacity;
    return channel;
}

void isimud_rt_channel_send(IsimudHandle *channel, const char *value) {
    const IsimudElement *element = channel->element;
    Item *item = needs(malloc(sizeof *item + (size_t)element->size));
    memcpy(item->value, value, (size_t)element->size);
    pack(item->value, element->move, &item->ring);
    item->next = NULL;
    LOCK(state_mutex);
    while (!channel->is_closed && channel->count == channel->capacity) {
        wait_for(channel);
    }
    if (channel->is_closed) {
        static const char message[] = "cannot send to a closed channel";
        isimud_rt_panic(message, sizeof message - 1);
    }
    if (channel->last == NULL) {
        channel->first = item;
    } else {
        channel->last->next = item;
    }
    channel->last = item;
    channel->count++;
    wake(channel);
    UNLOCK(state_mutex);
    isimud_rt_handle_release(channel);
}

/* Waits for a value. Returns whether there is one, as a closed channel may have none. */
int32_t isimud_rt_channel_next(IsimudHandle *channel, char *into) {
    LOCK(state_mutex);
    while (channel->count == 0 && !channel->is_closed) {
        wait_for(channel);
    }
    Item *item = channel->first;
    if (item != NULL) {
        channel->first = item->next;
        if (item->next == NULL) {
            channel->last = NULL;
        }
        channel->count--;
        wake(channel);
    }
    UNLOCK(state_mutex);
    if (item != NULL) {
        memcpy(into, item->value, (size_t)channel->element->size);
        adopt(&item->ring);
        free(item);
    }
    isimud_rt_handle_release(channel);
    return item != NULL;
}

IsimudList *isimud_rt_channel_receive(IsimudHandle *channel, char *into) {
    return isimud_rt_channel_next(channel, into) ? NULL
                                               : isimud_rt_error(text_of("the channel is closed"));
}

void isimud_rt_channel_close(IsimudHandle *channel) {
    LOCK(state_mutex);
    channel->is_closed = 1;
    wake(channel);
    UNLOCK(state_mutex);
    isimud_rt_handle_release(channel);
}

#endif

/* The functions of `std.db`. Each kind of database has a `DbDriver`, which uses the C library that
 * its makers offer. The library is loaded by the first connection, so other programs do not need
 * it. A connection stays in one thread, as an object with a `drop` cannot leave it. */

/* A `DB_DECIMAL` is read as text, and a `DB_BOOL` as a whole number. */
enum { DB_NULL, DB_INT, DB_FLOAT, DB_TEXT, DB_BYTES, DB_DECIMAL, DB_BOOL, DB_OTHER };

typedef struct DbStatement {
    /* NULL once the connection is closed. */
    struct DbConnection *connection;
    struct DbStatement *next;
    /* What the driver keeps, until the last row was read. */
    void *handle;
} DbStatement;

/* What fails leaves the reason in `failure`. */
typedef struct DbDriver {
    void (*close)(void *handle);
    void (*begin)(void *handle);
    /* Ends the transaction, and keeps or undoes what it changed. */
    void (*finish)(void *handle, _Bool keeps);
    void *(*prepare)(void *handle, const IsimudString *sql);
    void (*free_statement)(void *statement);
    /* How many `?` a statement has. */
    int64_t (*places)(void *statement);
    void (*set_null)(void *handle, void *statement, int64_t place);
    void (*set_int)(void *handle, void *statement, int64_t place, int64_t value);
    void (*set_bool)(void *handle, void *statement, int64_t place, _Bool value);
    void (*set_float)(void *handle, void *statement, int64_t place, double value);
    /* Takes the digits as text. NULL if the database has no exact fractions. */
    void (*set_decimal)(void *handle, void *statement, int64_t place, const IsimudString *text);
    void (*set_text)(void *handle, void *statement, int64_t place, const IsimudString *text);
    void (*set_bytes)(void *handle, void *statement, int64_t place, const char *bytes,
                      int64_t length);
    /* Goes to the next row, if there is one. */
    _Bool (*step)(void *handle, void *statement);
    /* Runs a statement to its end and returns how many rows it changed. */
    int64_t (*run)(void *handle, void *statement);
    int64_t (*columns)(void *statement);
    const char *(*column_name)(void *statement, int64_t column);
    int64_t (*kind)(void *statement, int64_t column);
    int64_t (*get_int)(void *statement, int64_t column);
    double (*get_float)(void *statement, int64_t column);
    /* Text or bytes, which stay until the next row. */
    const char *(*get_bytes)(void *statement, int64_t column, int64_t *length);
} DbDriver;

typedef struct DbConnection {
    const DbDriver *driver;
    void *handle;
    DbStatement *statements;
} DbConnection;

static void *known_or_panic(void *memory) {
    if (memory == NULL) {
        static const char message[] = "out of memory";
        isimud_rt_panic(message, sizeof message - 1);
    }
    return memory;
}

static int64_t new_connection(const DbDriver *driver, void *handle) {
    DbConnection *connection = known_or_panic(calloc(1, sizeof *connection));
    connection->driver = driver;
    connection->handle = handle;
    return (int64_t)(intptr_t)connection;
}

/* The functions of a library in use, each as `F(result, name, parameters)`. */
#define SQLITE_FUNCTIONS(F)                                                                        \
    F(int, sqlite3_open_v2, (const char *, void **, int, const char *))                            \
    F(int, sqlite3_close, (void *))                                                                \
    F(int, sqlite3_busy_timeout, (void *, int))                                                    \
    F(const char *, sqlite3_errmsg, (void *))                                                      \
    F(int, sqlite3_prepare_v2, (void *, const char *, int, void **, const char **))                \
    F(int, sqlite3_finalize, (void *))                                                             \
    F(int, sqlite3_bind_parameter_count, (void *))                                                 \
    F(int, sqlite3_bind_null, (void *, int))                                                       \
    F(int, sqlite3_bind_int64, (void *, int, long long))                                           \
    F(int, sqlite3_bind_double, (void *, int, double))                                             \
    F(int, sqlite3_bind_text, (void *, int, const char *, int, void *))                            \
    F(int, sqlite3_bind_blob, (void *, int, const void *, int, void *))                            \
    F(int, sqlite3_step, (void *))                                                                 \
    F(int, sqlite3_changes, (void *))                                                              \
    F(int, sqlite3_total_changes, (void *))                                                        \
    F(int, sqlite3_column_count, (void *))                                                         \
    F(const char *, sqlite3_column_name, (void *, int))                                            \
    F(int, sqlite3_column_type, (void *, int))                                                     \
    F(long long, sqlite3_column_int64, (void *, int))                                              \
    F(double, sqlite3_column_double, (void *, int))                                                \
    F(const void *, sqlite3_column_blob, (void *, int))                                            \
    F(int, sqlite3_column_bytes, (void *, int))

static struct {
    _Bool is_loaded;
#define DECLARE(result, name, parameters) result(*name) parameters;
    SQLITE_FUNCTIONS(DECLARE)
#undef DECLARE
} sqlite;

static void *load_library(const char *name) {
#ifdef _WIN32
    /* The libraries that one needs are next to it. */
    if (strchr(name, ':') != NULL) {
        return (void *)LoadLibraryExA(name, NULL, LOAD_WITH_ALTERED_SEARCH_PATH);
    }
    /* Not from the current folder, where anybody could have put one. */
    return (void *)LoadLibraryExA(name, NULL, LOAD_LIBRARY_SEARCH_DEFAULT_DIRS);
#else
    return dlopen(name, RTLD_NOW | RTLD_LOCAL);
#endif
}

static void *function_in(void *library, const char *name) {
#ifdef _WIN32
    return (void *)GetProcAddress((HMODULE)library, name);
#else
    return dlsym(library, name);
#endif
}

static _Bool load_sqlite(void) {
#ifdef _WIN32
    /* Windows has the second one itself. */
    static const char *const names[] = {"sqlite3.dll", "winsqlite3.dll"};
#elif defined(__APPLE__)
    static const char *const names[] = {"/usr/lib/libsqlite3.dylib"};
#else
    static const char *const names[] = {"libsqlite3.so.0", "libsqlite3.so"};
#endif
    LOCK(files_mutex);
    for (size_t i = 0; i < sizeof names / sizeof *names && !sqlite.is_loaded; i++) {
        void *library = load_library(names[i]);
        if (library == NULL) {
            continue;
        }
        _Bool has_all = 1;
        void *found;
#define FIND(result, name, parameters)                                                             \
    found = function_in(library, #name);                                                           \
    memcpy(&sqlite.name, &found, sizeof found);                                                    \
    has_all = has_all && found != NULL;
        SQLITE_FUNCTIONS(FIND)
#undef FIND
        sqlite.is_loaded = has_all;
    }
    _Bool is_loaded = sqlite.is_loaded;
    UNLOCK(files_mutex);
    return is_loaded;
}

static void sqlite_fails(void *handle) {
    failure = isimud_rt_string_append(text_of("SQLite: "), text_of(sqlite.sqlite3_errmsg(handle)));
}

static void *sqlite_open(IsimudString *path, _Bool read_only) {
    enum { READ_ONLY = 1, READ_WRITE = 2, CREATE = 4, WAIT = 5000 };
    if (!load_sqlite()) {
        isimud_rt_string_release(path);
        failure = text_of("SQLite is not installed: look for `sqlite` or `libsqlite3` in the "
                          "packages of the system");
        return NULL;
    }
    void *handle = NULL;
    char *name = malloc((size_t)path->length + 1);
    if (name == NULL || memchr(path->bytes, 0, (size_t)path->length) != NULL) {
        free(name);
        fail_with_file("cannot open ", path, "a path cannot contain a zero byte");
        return NULL;
    }
    memcpy(name, path->bytes, (size_t)path->length);
    name[path->length] = 0;
    int code = sqlite.sqlite3_open_v2(name, &handle, read_only ? READ_ONLY : READ_WRITE | CREATE,
                                      NULL);
    free(name);
    if (code != 0) {
        fail_with_file("cannot open ", path,
                       handle == NULL ? "out of memory" : sqlite.sqlite3_errmsg(handle));
        (void)sqlite.sqlite3_close(handle);
        return NULL;
    }
    isimud_rt_string_release(path);
    /* Others may be writing to the same file. */
    (void)sqlite.sqlite3_busy_timeout(handle, WAIT);
    return handle;
}

static void sqlite_close(void *handle) {
    (void)sqlite.sqlite3_close(handle);
}

static void *sqlite_prepare(void *handle, const IsimudString *sql) {
    if (sql->length > INT32_MAX || memchr(sql->bytes, 0, (size_t)sql->length) != NULL) {
        failure = text_of("a statement cannot contain a zero byte or be this long");
        return NULL;
    }
    void *statement = NULL;
    const char *rest = sql->bytes;
    const char *end = sql->bytes + sql->length;
    if (sqlite.sqlite3_prepare_v2(handle, rest, (int)sql->length, &statement, &rest) != 0) {
        sqlite_fails(handle);
        return NULL;
    }
    if (statement == NULL) {
        failure = text_of("there is no statement to run");
        return NULL;
    }
    /* Comments and more `;` can follow. */
    void *other = NULL;
    while (rest < end && other == NULL) {
        const char *start = rest;
        int code = sqlite.sqlite3_prepare_v2(handle, start, (int)(end - start), &other, &rest);
        if (code != 0 || other != NULL) {
            (void)sqlite.sqlite3_finalize(other);
            (void)sqlite.sqlite3_finalize(statement);
            failure = text_of("only one statement can run at a time");
            return NULL;
        }
        if (rest == start) {
            break;
        }
    }
    return statement;
}

static void sqlite_free_statement(void *statement) {
    (void)sqlite.sqlite3_finalize(statement);
}

static int64_t sqlite_places(void *statement) {
    return sqlite.sqlite3_bind_parameter_count(statement);
}

/* Lets SQLite copy what it gets. */
#define SQLITE_COPY ((void *)(intptr_t)-1)

static void sqlite_check(void *handle, int code) {
    if (code != 0) {
        sqlite_fails(handle);
    }
}

static void sqlite_set_null(void *handle, void *statement, int64_t place) {
    sqlite_check(handle, sqlite.sqlite3_bind_null(statement, (int)place));
}

static void sqlite_set_int(void *handle, void *statement, int64_t place, int64_t value) {
    sqlite_check(handle, sqlite.sqlite3_bind_int64(statement, (int)place, value));
}

static void sqlite_set_float(void *handle, void *statement, int64_t place, double value) {
    if (value != value) {
        /* It would become NULL. */
        failure = text_of("SQLite cannot keep a `float` that is not a number");
        return;
    }
    sqlite_check(handle, sqlite.sqlite3_bind_double(statement, (int)place, value));
}

static void sqlite_set_text(void *handle, void *statement, int64_t place, const IsimudString *text) {
    sqlite_check(handle, sqlite.sqlite3_bind_text(statement, (int)place, text->bytes,
                                                  (int)text->length, SQLITE_COPY));
}

static void sqlite_set_bytes(void *handle, void *statement, int64_t place, const char *bytes,
                             int64_t length) {
    if (length > INT32_MAX) {
        failure = text_of("SQLite: string or blob too big");
        return;
    }
    /* Without an address, no bytes would be NULL. */
    sqlite_check(handle, sqlite.sqlite3_bind_blob(statement, (int)place, length == 0 ? "" : bytes,
                                                  (int)length, SQLITE_COPY));
}

static _Bool sqlite_step(void *handle, void *statement) {
    enum { ROW = 100, DONE = 101 };
    int code = sqlite.sqlite3_step(statement);
    if (code != ROW && code != DONE) {
        sqlite_fails(handle);
    }
    return code == ROW;
}

static int64_t sqlite_run(void *handle, void *statement) {
    int before = sqlite.sqlite3_total_changes(handle);
    while (sqlite_step(handle, statement)) {
    }
    /* `sqlite3_changes` still has the number of an earlier statement if this one changes none. */
    return sqlite.sqlite3_total_changes(handle) == before ? 0 : sqlite.sqlite3_changes(handle);
}

static int64_t sqlite_columns(void *statement) {
    return sqlite.sqlite3_column_count(statement);
}

static const char *sqlite_column_name(void *statement, int64_t column) {
    return sqlite.sqlite3_column_name(statement, (int)column);
}

static int64_t sqlite_kind(void *statement, int64_t column) {
    static const int64_t kinds[] = {DB_NULL, DB_INT, DB_FLOAT, DB_TEXT, DB_BYTES, DB_NULL};
    int type = sqlite.sqlite3_column_type(statement, (int)column);
    return kinds[type >= 0 && type <= 5 ? type : 0];
}

static int64_t sqlite_get_int(void *statement, int64_t column) {
    return sqlite.sqlite3_column_int64(statement, (int)column);
}

static double sqlite_get_float(void *statement, int64_t column) {
    return sqlite.sqlite3_column_double(statement, (int)column);
}

static const char *sqlite_get_bytes(void *statement, int64_t column, int64_t *length) {
    /* The bytes come first, as their number can change with them. */
    const char *bytes = sqlite.sqlite3_column_blob(statement, (int)column);
    *length = sqlite.sqlite3_column_bytes(statement, (int)column);
    return bytes;
}

static void sqlite_set_bool(void *handle, void *statement, int64_t place, _Bool value) {
    sqlite_set_int(handle, statement, place, value);
}

static void sqlite_command(void *handle, const char *text) {
    void *statement = NULL;
    if (sqlite.sqlite3_prepare_v2(handle, text, -1, &statement, NULL) != 0) {
        sqlite_fails(handle);
        return;
    }
    (void)sqlite_step(handle, statement);
    (void)sqlite.sqlite3_finalize(statement);
}

static void sqlite_begin(void *handle) {
    sqlite_command(handle, "begin");
}

static void sqlite_finish(void *handle, _Bool keeps) {
    sqlite_command(handle, keeps ? "commit" : "rollback");
}

static const DbDriver sqlite_driver = {
    .close = sqlite_close,
    .begin = sqlite_begin,
    .finish = sqlite_finish,
    .prepare = sqlite_prepare,
    .free_statement = sqlite_free_statement,
    .places = sqlite_places,
    .set_null = sqlite_set_null,
    .set_int = sqlite_set_int,
    .set_bool = sqlite_set_bool,
    .set_float = sqlite_set_float,
    .set_text = sqlite_set_text,
    .set_bytes = sqlite_set_bytes,
    .step = sqlite_step,
    .run = sqlite_run,
    .columns = sqlite_columns,
    .column_name = sqlite_column_name,
    .kind = sqlite_kind,
    .get_int = sqlite_get_int,
    .get_float = sqlite_get_float,
    .get_bytes = sqlite_get_bytes,
};

int64_t isimud_rt_db_open_sqlite(IsimudString *path, _Bool read_only) {
    void *handle = sqlite_open(path, read_only);
    return handle == NULL ? 0 : new_connection(&sqlite_driver, handle);
}

/* The client library of a server: the one that a variable names, or the first of these. */
static void *load_client(const char *variable, const char *const *names, size_t count) {
    const char *chosen = getenv(variable);
    if (chosen != NULL && chosen[0] != 0) {
        return load_library(chosen);
    }
    void *library = NULL;
    for (size_t i = 0; i < count && library == NULL; i++) {
        library = load_library(names[i]);
    }
    return library;
}

static void client_is_missing(const char *database, const char *variable, const char *install) {
    IsimudString *start = text_of("the client library of ");
    const char *chosen = getenv(variable);
    if (chosen == NULL || chosen[0] == 0) {
        const char *const parts[] = {database, " was not found: ", install,
                                     ", or put the path of the library in `", variable, "`"};
        for (size_t i = 0; i < sizeof parts / sizeof *parts; i++) {
            start = isimud_rt_string_append(start, text_of(parts[i]));
        }
        failure = start;
        return;
    }
    start = isimud_rt_string_append(isimud_rt_string_append(text_of("cannot load "), start),
                                  isimud_rt_string_append(text_of(database), text_of(" from ")));
    IsimudString *reason = isimud_rt_string_append(
        isimud_rt_string_append(text_of(", which `"), text_of(variable)), text_of("` names"));
#ifndef _WIN32
    /* It can also be there and need another library that is not. */
    const char *known = dlerror();
    if (known != NULL) {
        reason = isimud_rt_string_append(isimud_rt_string_append(reason, text_of(": ")),
                                       text_of(known));
    }
#endif
    fail_about("", text_of(chosen), reason);
    failure = isimud_rt_string_append(start, failure);
}

/* Firebird, through the functions in C that its client library has had since before version 2.5.
 * The numbers are those of its `ibase.h`. */

typedef intptr_t FbStatus;
typedef unsigned int FbHandle;

typedef struct FbVariable {
    short type, scale, subtype, length;
    char *data;
    short *is_null;
    short name_length;
    char name[32];
    short relation_length;
    char relation[32];
    short owner_length;
    char owner[32];
    short alias_length;
    char alias[32];
} FbVariable;

typedef struct FbVariables {
    short version;
    char id[8];
    int bytes;
    short room, count;
    FbVariable all[1];
} FbVariables;

typedef struct FbBlobId {
    int high;
    unsigned int low;
} FbBlobId;

typedef struct FbStart {
    FbHandle *database;
    int length;
    const char *options;
} FbStart;

#define FIREBIRD_FUNCTIONS(F)                                                                      \
    F(FbStatus, isc_attach_database,                                                               \
      (FbStatus *, short, const char *, FbHandle *, short, const char *))                          \
    F(FbStatus, isc_detach_database, (FbStatus *, FbHandle *))                                     \
    F(FbStatus, isc_start_multiple, (FbStatus *, FbHandle *, short, void *))                       \
    F(FbStatus, isc_commit_transaction, (FbStatus *, FbHandle *))                                  \
    F(FbStatus, isc_rollback_transaction, (FbStatus *, FbHandle *))                                \
    F(FbStatus, isc_dsql_allocate_statement, (FbStatus *, FbHandle *, FbHandle *))                 \
    F(FbStatus, isc_dsql_prepare,                                                                  \
      (FbStatus *, FbHandle *, FbHandle *, unsigned short, const char *, unsigned short,           \
       FbVariables *))                                                                             \
    F(FbStatus, isc_dsql_describe, (FbStatus *, FbHandle *, unsigned short, FbVariables *))        \
    F(FbStatus, isc_dsql_describe_bind, (FbStatus *, FbHandle *, unsigned short, FbVariables *))   \
    F(FbStatus, isc_dsql_execute,                                                                  \
      (FbStatus *, FbHandle *, FbHandle *, unsigned short, const FbVariables *))                   \
    F(FbStatus, isc_dsql_execute2,                                                                 \
      (FbStatus *, FbHandle *, FbHandle *, unsigned short, const FbVariables *,                    \
       const FbVariables *))                                                                       \
    F(FbStatus, isc_dsql_fetch, (FbStatus *, FbHandle *, unsigned short, const FbVariables *))     \
    F(FbStatus, isc_dsql_free_statement, (FbStatus *, FbHandle *, unsigned short))                 \
    F(FbStatus, isc_dsql_sql_info,                                                                 \
      (FbStatus *, FbHandle *, short, const char *, short, char *))                                \
    F(FbStatus, isc_create_blob2,                                                                  \
      (FbStatus *, FbHandle *, FbHandle *, FbHandle *, FbBlobId *, short, const char *))           \
    F(FbStatus, isc_open_blob2,                                                                    \
      (FbStatus *, FbHandle *, FbHandle *, FbHandle *, FbBlobId *, unsigned short,                 \
       const unsigned char *))                                                                     \
    F(FbStatus, isc_put_segment, (FbStatus *, FbHandle *, unsigned short, const char *))           \
    F(FbStatus, isc_get_segment,                                                                   \
      (FbStatus *, FbHandle *, unsigned short *, unsigned short, char *))                          \
    F(FbStatus, isc_close_blob, (FbStatus *, FbHandle *))                                          \
    F(FbStatus, isc_cancel_blob, (FbStatus *, FbHandle *))                                         \
    F(int, fb_interpret, (char *, unsigned int, const FbStatus **))

static struct {
    _Bool is_loaded;
#define DECLARE(result, name, parameters) result(*name) parameters;
    FIREBIRD_FUNCTIONS(DECLARE)
#undef DECLARE
} firebird;

enum {
    FB_DIALECT = 3,
    FB_VARYING = 448,
    FB_TEXT = 452,
    FB_DOUBLE = 480,
    FB_FLOAT = 482,
    FB_LONG = 496,
    FB_SHORT = 500,
    FB_TIMESTAMP = 510,
    FB_BLOB = 520,
    FB_ARRAY = 540,
    FB_TIME = 560,
    FB_DATE = 570,
    FB_INT64 = 580,
    FB_BOOLEAN = 32764,
    /* Those between this and `FB_BOOLEAN` have forms of their own: time zones and wide numbers. */
    FB_FIRST_NEW = 32748,
    FB_OCTETS = 1,
    FB_UTF8 = 4
};

typedef struct FbConnection {
    FbHandle handle;
    /* The transaction between `begin` and its end, or 0. */
    FbHandle transaction;
    /* Which one it is, as handles are used again. */
    int64_t number;
    _Bool read_only;
} FbConnection;

typedef struct FbStatement {
    FbConnection *connection;
    FbHandle handle;
    /* One of its own, or 0 if it is part of that of the connection. */
    FbHandle own;
    int64_t number;
    int kind;
    _Bool has_run, has_failed, is_done;
    FbVariables *in, *out;
    /* A type that every column was asked for in, and room for each. */
    int64_t *kinds;
    char *rows;
    /* The names of the columns, each with a zero after it. */
    char (*names)[32];
    /* What `get_bytes` gave last, if it is not in `rows`. */
    char *made;
    int64_t made_length;
    int64_t made_column;
} FbStatement;

static _Bool load_firebird(void) {
#ifdef _WIN32
    static const char *const names[] = {
        "fbclient.dll",
        "C:\\Program Files\\Firebird\\Firebird_5_0\\fbclient.dll",
        "C:\\Program Files\\Firebird\\Firebird_4_0\\fbclient.dll",
        "C:\\Program Files\\Firebird\\Firebird_3_0\\fbclient.dll",
        "C:\\Program Files\\Firebird\\Firebird_2_5\\bin\\fbclient.dll",
    };
#elif defined(__APPLE__)
    static const char *const names[] = {
        "/Library/Frameworks/Firebird.framework/Versions/A/Libraries/libfbclient.dylib",
        "libfbclient.dylib"};
#else
    static const char *const names[] = {"libfbclient.so.2", "/opt/firebird/lib/libfbclient.so.2",
                                        "libfbclient.so"};
#endif
    LOCK(files_mutex);
    void *library =
        firebird.is_loaded
            ? NULL
            : load_client("ISIMUD_FIREBIRD_LIBRARY", names, sizeof names / sizeof *names);
    if (library != NULL) {
        _Bool has_all = 1;
        void *found;
#define FIND(result, name, parameters)                                                             \
    found = function_in(library, #name);                                                           \
    memcpy(&firebird.name, &found, sizeof found);                                                  \
    has_all = has_all && found != NULL;
        FIREBIRD_FUNCTIONS(FIND)
#undef FIND
        firebird.is_loaded = has_all;
    }
    _Bool is_loaded = firebird.is_loaded;
    UNLOCK(files_mutex);
    if (!is_loaded) {
        client_is_missing("Firebird", "ISIMUD_FIREBIRD_LIBRARY",
                          "install `libfbclient2`, `libfbclient` or Firebird itself");
    }
    return is_loaded;
}

/* The lines of an error, without those that only have its number. */
static IsimudString *firebird_reason(const FbStatus *status) {
    IsimudString *all = text_of("");
    char line[1024];
    while (firebird.fb_interpret(line, sizeof line, &status) > 0) {
        if (strcmp(line, "Dynamic SQL Error") == 0 ||
            strncmp(line, "SQL error code", strlen("SQL error code")) == 0) {
            continue;
        }
        /* Before it knows the connection, the library writes as the system does. */
        for (char *at = line; !is_utf8(line, (int64_t)strlen(line)) && *at != 0; at++) {
            *at = (unsigned char)*at < 128 ? *at : '?';
        }
        if (all->length > 0) {
            all = isimud_rt_string_append(all, text_of(", "));
        }
        all = isimud_rt_string_append(all, text_of(line[0] == '-' ? line + 1 : line));
    }
    return all;
}

static void firebird_fails(const FbStatus *status) {
    failure = isimud_rt_string_append(text_of("Firebird: "), firebird_reason(status));
}

/* Starts a transaction that sees what others have committed, and waits up to 5 seconds for them. */
static FbHandle firebird_start(FbConnection *connection) {
    enum { VERSION = 3, WAIT = 6, READ = 8, WRITE = 9, COMMITTED = 15, NEWEST = 17, LIMIT = 21 };
    const char options[] = {
        VERSION, COMMITTED, NEWEST, WAIT, LIMIT, 4, 5, 0, 0, 0,
        (char)(connection->read_only ? READ : WRITE)};
    FbStatus status[20];
    FbHandle transaction = 0;
    FbStart start = {&connection->handle, sizeof options, options};
    if (firebird.isc_start_multiple(status, &transaction, 1, &start) != 0) {
        firebird_fails(status);
        return 0;
    }
    return transaction;
}

/* Adds an option to those of a connection. Returns the new length, or 0 if it does not fit. */
static size_t firebird_option(char *options, size_t at, char kind, const IsimudString *value) {
    if (value->length > 255) {
        return 0;
    }
    options[at] = kind;
    options[at + 1] = (char)value->length;
    memcpy(options + at + 2, value->bytes, (size_t)value->length);
    return at + 2 + (size_t)value->length;
}

static void firebird_close(void *handle) {
    FbConnection *connection = handle;
    FbStatus status[20];
    if (connection->transaction != 0) {
        (void)firebird.isc_rollback_transaction(status, &connection->transaction);
    }
    (void)firebird.isc_detach_database(status, &connection->handle);
    free(connection);
}

static void firebird_free_statement(void *handle) {
    enum { DROP = 2 };
    FbStatement *statement = handle;
    FbStatus status[20];
    if (statement->handle != 0) {
        (void)firebird.isc_dsql_free_statement(status, &statement->handle, DROP);
    }
    if (statement->own != 0) {
        /* A row that `returning` gave counts, also if nobody asked for the next one. */
        if (statement->has_failed || !statement->has_run ||
            firebird.isc_commit_transaction(status, &statement->own) != 0) {
            (void)firebird.isc_rollback_transaction(status, &statement->own);
        }
    }
    if (statement->in != NULL) {
        for (int i = 0; i < statement->in->count; i++) {
            free(statement->in->all[i].data);
            free(statement->in->all[i].is_null);
        }
    }
    free(statement->in);
    free(statement->out);
    free(statement->kinds);
    free(statement->rows);
    free(statement->names);
    free(statement->made);
    free(statement);
}

static FbVariables *new_variables(short count) {
    size_t size = sizeof(FbVariables) + (size_t)count * sizeof(FbVariable);
    FbVariables *made = known_or_panic(calloc(1, size));
    made->version = 1;
    made->room = count;
    return made;
}

static int little_endian(const char *bytes, int length) {
    unsigned int value = 0;
    for (int i = 0; i < length && i < 4; i++) {
        value |= (unsigned int)(unsigned char)bytes[i] << (8 * i);
    }
    return (int)value;
}

/* Chooses how each column comes, and makes room for a row. */
static void firebird_prepare_row(FbStatement *statement) {
    FbVariables *out = statement->out;
    size_t count = (size_t)out->count;
    statement->kinds = known_or_panic(calloc(count + 1, sizeof *statement->kinds));
    statement->names = known_or_panic(calloc(count + 1, sizeof *statement->names));
    size_t size = 0;
    for (size_t i = 0; i < count; i++) {
        FbVariable *column = &out->all[i];
        int length = column->alias_length < 31 ? column->alias_length : 31;
        memcpy(statement->names[i], column->alias, length < 0 ? 0 : (size_t)length);
        int type = column->type & ~1;
        _Bool is_new = type >= FB_FIRST_NEW && type < FB_BOOLEAN;
        int64_t kind = DB_TEXT;
        if (type == FB_SHORT || type == FB_LONG || type == FB_INT64) {
            kind = column->scale < 0 ? DB_DECIMAL : DB_INT;
        } else if (type == FB_FLOAT || type == FB_DOUBLE) {
            kind = DB_FLOAT;
        } else if (type == FB_BOOLEAN) {
            kind = DB_BOOL;
        } else if (type == FB_BLOB) {
            kind = column->subtype == 1 ? DB_TEXT : DB_BYTES;
        } else if (type == FB_TEXT || type == FB_VARYING) {
            kind = (column->subtype & 255) == FB_OCTETS ? DB_BYTES : DB_TEXT;
        } else if (type == FB_DATE || type == FB_TIME || type == FB_TIMESTAMP) {
            kind = DB_TEXT;
        } else if (is_new) {
            /* The server writes these. */
            enum { INT128 = 32752, DECIMAL16 = 32760, DECIMAL34 = 32762 };
            _Bool is_number = type == INT128 || type == DECIMAL16 || type == DECIMAL34;
            kind = is_number ? DB_DECIMAL : DB_TEXT;
            type = FB_VARYING;
            /* The server counts four bytes for each letter. */
            column->length = 512;
            column->scale = 0;
            column->subtype = FB_UTF8;
        } else {
            kind = DB_OTHER;
        }
        statement->kinds[i] = kind;
        /* An odd type can be NULL. */
        column->type = (short)(type | 1);
        size += (size_t)(unsigned short)column->length + 2 * sizeof(int64_t) + 2;
    }
    statement->rows = known_or_panic(calloc(1, size + 1));
    size_t at = 0;
    for (size_t i = 0; i < count; i++) {
        FbVariable *column = &out->all[i];
        /* First the flag, in the place of a whole number, so that the data is aligned. */
        column->is_null = (short *)(void *)(statement->rows + at);
        column->data = statement->rows + at + sizeof(int64_t);
        size_t length = sizeof(int64_t) + (size_t)(unsigned short)column->length + 2;
        at += (length + sizeof(int64_t) - 1) / sizeof(int64_t) * sizeof(int64_t);
    }
}

static void *firebird_prepare(void *handle, const IsimudString *sql) {
    enum { TYPE = 21, START = 9, COMMIT = 10, ROLLBACK = 11 };
    FbConnection *connection = handle;
    FbStatus status[20];
    _Bool is_empty = 1;
    for (int64_t i = 0; i < sql->length; i++) {
        is_empty = is_empty && strchr(" \t\r\n;", sql->bytes[i]) != NULL && sql->bytes[i] != 0;
    }
    if (is_empty) {
        failure = text_of("there is no statement to run");
        return NULL;
    }
    if (memchr(sql->bytes, 0, (size_t)sql->length) != NULL) {
        failure = text_of("a statement cannot contain a zero byte or be this long");
        return NULL;
    }
    FbStatement *statement = known_or_panic(calloc(1, sizeof *statement));
    char *text = known_or_panic(malloc((size_t)sql->length + 1));
    memcpy(text, sql->bytes, (size_t)sql->length);
    text[sql->length] = 0;
    statement->connection = connection;
    statement->number = connection->number;
    statement->made_column = -1;
    statement->out = new_variables(1);
    statement->in = new_variables(1);
    if (connection->transaction == 0) {
        statement->own = firebird_start(connection);
        if (statement->own == 0) {
            free(text);
            firebird_free_statement(statement);
            return NULL;
        }
    }
    FbHandle *transaction = statement->own != 0 ? &statement->own : &connection->transaction;
    const char question[] = {TYPE};
    char answer[16] = {0};
    /* Without a length, the text ends at its zero. */
    _Bool is_right =
        firebird.isc_dsql_allocate_statement(status, &connection->handle, &statement->handle) ==
            0 &&
        firebird.isc_dsql_prepare(status, transaction, &statement->handle, 0, text, FB_DIALECT,
                                  statement->out) == 0 &&
        firebird.isc_dsql_sql_info(status, &statement->handle, sizeof question, question,
                                   sizeof answer, answer) == 0 &&
        firebird.isc_dsql_describe_bind(status, &statement->handle, 1, statement->in) == 0;
    free(text);
    if (is_right && statement->out->count > statement->out->room) {
        short count = statement->out->count;
        free(statement->out);
        statement->out = new_variables(count);
        is_right =
            firebird.isc_dsql_describe(status, &statement->handle, 1, statement->out) == 0;
    }
    if (is_right && statement->in->count > statement->in->room) {
        short count = statement->in->count;
        free(statement->in);
        statement->in = new_variables(count);
        is_right =
            firebird.isc_dsql_describe_bind(status, &statement->handle, 1, statement->in) == 0;
    }
    if (!is_right) {
        firebird_fails(status);
        /* Nothing in them was allocated. */
        statement->in->count = 0;
        firebird_free_statement(statement);
        return NULL;
    }
    statement->kind =
        answer[0] == TYPE ? little_endian(answer + 3, little_endian(answer + 1, 2)) : 0;
    if (statement->kind == START || statement->kind == COMMIT || statement->kind == ROLLBACK) {
        failure = text_of(statement->kind == START    ? "for a transaction, use `begin()`"
                          : statement->kind == COMMIT ? "to end a transaction, use `commit()`"
                                                      : "to end a transaction, use `rollback()`");
        firebird_free_statement(statement);
        return NULL;
    }
    firebird_prepare_row(statement);
    return statement;
}

static int64_t firebird_places(void *statement) {
    return ((FbStatement *)statement)->in->count;
}

/* Room for the value of a `?`, which comes in the type that it has here. The server converts it. */
static FbVariable *firebird_place(FbStatement *statement, int64_t place, int type, size_t length) {
    FbVariable *variable = &statement->in->all[place - 1];
    variable->type = (short)(type | 1);
    variable->scale = 0;
    variable->length = (short)length;
    variable->data = known_or_panic(calloc(1, length + 1));
    variable->is_null = known_or_panic(calloc(1, sizeof(short)));
    return variable;
}

static void firebird_set_null(void *handle, void *statement, int64_t place) {
    (void)handle;
    FbVariable *variable = firebird_place(statement, place, FB_TEXT, 1);
    *variable->is_null = -1;
}

static void firebird_set_int(void *handle, void *statement, int64_t place, int64_t value) {
    (void)handle;
    FbVariable *variable = firebird_place(statement, place, FB_INT64, sizeof value);
    memcpy(variable->data, &value, sizeof value);
}

static void firebird_set_bool(void *handle, void *statement, int64_t place, _Bool value) {
    /* Before version 3 there was no such type, and columns with 0 and 1 stand for it. */
    int type = ((FbStatement *)statement)->in->all[place - 1].type & ~1;
    if (type != FB_BOOLEAN) {
        firebird_set_int(handle, statement, place, value);
        return;
    }
    firebird_place(statement, place, FB_BOOLEAN, 1)->data[0] = (char)value;
}

static void firebird_set_float(void *handle, void *statement, int64_t place, double value) {
    (void)handle;
    FbVariable *variable = firebird_place(statement, place, FB_DOUBLE, sizeof value);
    memcpy(variable->data, &value, sizeof value);
}

/* Text and bytes. Those for a BLOB are written to one, which the value then names. */
static void firebird_set_all(FbStatement *statement, int64_t place, const char *bytes,
                             int64_t length, short set) {
    enum { MOST = 32765, PIECE = 32000 };
    int type = statement->in->all[place - 1].type & ~1;
    if (type != FB_BLOB) {
        if (length > MOST) {
            failure = text_of("Firebird takes at most 32765 bytes in a value that is not a BLOB");
            return;
        }
        FbVariable *variable = firebird_place(statement, place, FB_TEXT, (size_t)length);
        variable->subtype = set;
        if (length > 0) {
            memcpy(variable->data, bytes, (size_t)length);
        }
        return;
    }
    FbConnection *connection = statement->connection;
    FbHandle *transaction = statement->own != 0 ? &statement->own : &connection->transaction;
    FbStatus status[20], ignored[20];
    FbHandle blob = 0;
    FbBlobId id = {0, 0};
    _Bool is_right = firebird.isc_create_blob2(status, &connection->handle, transaction, &blob,
                                               &id, 0, NULL) == 0;
    for (int64_t at = 0; is_right && at < length;) {
        int64_t size = length - at < PIECE ? length - at : PIECE;
        /* A letter of several bytes stays whole. */
        while (set == FB_UTF8 && at + size < length && ((unsigned char)bytes[at + size] & 192) == 128) {
            size--;
        }
        is_right =
            firebird.isc_put_segment(status, &blob, (unsigned short)size, bytes + at) == 0;
        at += size;
    }
    is_right = is_right && firebird.isc_close_blob(status, &blob) == 0;
    if (!is_right) {
        firebird_fails(status);
        if (blob != 0) {
            (void)firebird.isc_cancel_blob(ignored, &blob);
        }
        return;
    }
    FbVariable *variable = firebird_place(statement, place, FB_BLOB, sizeof id);
    memcpy(variable->data, &id, sizeof id);
}

static void firebird_set_text(void *handle, void *statement, int64_t place,
                              const IsimudString *text) {
    (void)handle;
    firebird_set_all(statement, place, text->bytes, text->length, FB_UTF8);
}

static void firebird_set_bytes(void *handle, void *statement, int64_t place, const char *bytes,
                               int64_t length) {
    (void)handle;
    firebird_set_all(statement, place, bytes, length, FB_OCTETS);
}

/* The digits are exact, so they can go as a whole number with a scale, or as text if it is large. */
static void firebird_set_decimal(void *handle, void *statement, int64_t place,
                                 const IsimudString *text) {
    uint64_t digits = 0;
    int scale = 0;
    _Bool is_negative = text->bytes[0] == '-', is_after = 0;
    for (int64_t i = is_negative; i < text->length; i++) {
        if (text->bytes[i] == '.') {
            is_after = 1;
            continue;
        }
        uint64_t digit = (uint64_t)(text->bytes[i] - '0');
        if (digits > ((uint64_t)INT64_MAX - digit) / 10) {
            firebird_set_text(handle, statement, place, text);
            return;
        }
        digits = digits * 10 + digit;
        scale -= is_after;
    }
    /* A scale past the digits of the type is refused. */
    if (scale < -18) {
        firebird_set_text(handle, statement, place, text);
        return;
    }
    int64_t value = is_negative ? -(int64_t)digits : (int64_t)digits;
    firebird_set_int(handle, statement, place, value);
    ((FbStatement *)statement)->in->all[place - 1].scale = (short)scale;
}

/* Runs the statement if it did not yet. A failure leaves nothing of what it changed. */
static _Bool firebird_execute(FbStatement *statement) {
    enum { PROCEDURE = 8 };
    FbConnection *connection = statement->connection;
    FbHandle *transaction = statement->own != 0 ? &statement->own : &connection->transaction;
    FbStatus status[20];
    statement->has_run = 1;
    FbStatus code =
        statement->kind == PROCEDURE && statement->out->count > 0
            ? firebird.isc_dsql_execute2(status, transaction, &statement->handle, 1, statement->in,
                                         statement->out)
            : firebird.isc_dsql_execute(status, transaction, &statement->handle, 1,
                                        statement->in);
    if (code != 0) {
        statement->has_failed = 1;
        firebird_fails(status);
    }
    return code == 0;
}

static _Bool firebird_step(void *handle, void *of) {
    enum { SELECT = 1, PROCEDURE = 8, SELECT_FOR_UPDATE = 12, NO_MORE = 100 };
    FbStatement *statement = of;
    FbConnection *connection = handle;
    FbStatus status[20];
    statement->made_column = -1;
    if (statement->own == 0 && statement->number != connection->number) {
        failure = text_of("the transaction that these rows were part of is over");
        /* Its handles went with it. */
        statement->has_failed = 1;
        return 0;
    }
    _Bool is_first = !statement->has_run;
    if (is_first && !firebird_execute(statement)) {
        return 0;
    }
    if (statement->kind == PROCEDURE) {
        return is_first && statement->out->count > 0;
    }
    if (statement->kind != SELECT && statement->kind != SELECT_FOR_UPDATE) {
        return 0;
    }
    FbStatus code = firebird.isc_dsql_fetch(status, &statement->handle, 1, statement->out);
    if (code != 0 && code != NO_MORE) {
        statement->has_failed = 1;
        firebird_fails(status);
    }
    return code == 0;
}

/* Commits a statement that is a transaction of its own, whose failure counts. */
static void firebird_settle(FbStatement *statement) {
    FbStatus status[20];
    statement->is_done = 1;
    if (statement->own != 0 && !statement->has_failed &&
        firebird.isc_commit_transaction(status, &statement->own) != 0) {
        statement->has_failed = 1;
        firebird_fails(status);
    }
}

/* The next row, for a program that reads them. What the statement changed is kept as soon as
 * nothing else needs its transaction: a BLOB of the row is read from it. */
static _Bool firebird_next(void *handle, void *of) {
    enum { PROCEDURE = 8 };
    FbStatement *statement = of;
    if (statement->is_done) {
        return 0;
    }
    _Bool has_row = firebird_step(handle, statement);
    _Bool is_last = !has_row || statement->kind == PROCEDURE;
    for (int i = 0; has_row && i < statement->out->count; i++) {
        is_last = is_last && (statement->out->all[i].type & ~1) != FB_BLOB;
    }
    if (is_last && failure == NULL) {
        firebird_settle(statement);
    }
    return has_row && failure == NULL;
}

static int64_t firebird_run(void *handle, void *of) {
    enum { RECORDS = 23, SELECTED = 13, END = 1 };
    FbStatement *statement = of;
    FbStatus status[20];
    while (firebird_step(handle, statement)) {
    }
    if (failure != NULL) {
        return 0;
    }
    const char question[] = {RECORDS};
    char answer[128] = {0};
    int64_t changed = 0;
    if (firebird.isc_dsql_sql_info(status, &statement->handle, sizeof question, question,
                                   sizeof answer, answer) == 0 &&
        answer[0] == RECORDS) {
        /* A kind of change, the length of its number and the number, until the end. */
        size_t at = 3;
        while (at + 3 <= sizeof answer && answer[at] != END && answer[at] != 0) {
            int length = little_endian(answer + at + 1, 2);
            if (length < 0 || at + 3 + (size_t)length > sizeof answer) {
                break;
            }
            changed += answer[at] == SELECTED ? 0 : little_endian(answer + at + 3, length);
            at += 3 + (size_t)length;
        }
    }
    firebird_settle(statement);
    return changed;
}

static int64_t firebird_columns(void *statement) {
    return ((FbStatement *)statement)->out->count;
}

static const char *firebird_column_name(void *statement, int64_t column) {
    return ((FbStatement *)statement)->names[column];
}

static int64_t firebird_kind(void *of, int64_t column) {
    FbStatement *statement = of;
    return *statement->out->all[column].is_null < 0 ? DB_NULL : statement->kinds[column];
}

static int64_t firebird_get_int(void *of, int64_t column) {
    const FbVariable *variable = &((FbStatement *)of)->out->all[column];
    int64_t whole = 0;
    int medium = 0;
    short small = 0;
    switch (variable->type & ~1) {
    case FB_SHORT:
        memcpy(&small, variable->data, sizeof small);
        return small;
    case FB_LONG:
        memcpy(&medium, variable->data, sizeof medium);
        return medium;
    case FB_BOOLEAN:
        return variable->data[0] != 0;
    default:
        memcpy(&whole, variable->data, sizeof whole);
        return whole;
    }
}

static double firebird_get_float(void *of, int64_t column) {
    const FbVariable *variable = &((FbStatement *)of)->out->all[column];
    if ((variable->type & ~1) == FB_DOUBLE) {
        double value = 0;
        memcpy(&value, variable->data, sizeof value);
        return value;
    }
    /* The digits that a number of this size has, so that 0.1 stays 0.1. */
    float value = 0;
    memcpy(&value, variable->data, sizeof value);
    char text[32];
    for (int digits = 6; digits <= 9; digits++) {
        snprintf(text, sizeof text, "%.*g", digits, (double)value);
        if (strtof(text, NULL) == value) {
            break;
        }
    }
    return strtod(text, NULL);
}

/* Reads a BLOB whole. */
static void firebird_read_blob(FbStatement *statement, const FbVariable *variable) {
    enum { PIECE = 32000 };
    const FbStatus more = 335544366, end = 335544367;
    FbConnection *connection = statement->connection;
    FbHandle *transaction = statement->own != 0 ? &statement->own : &connection->transaction;
    FbStatus status[20], ignored[20];
    FbHandle blob = 0;
    FbBlobId id;
    memcpy(&id, variable->data, sizeof id);
    FbStatus code = firebird.isc_open_blob2(status, &connection->handle, transaction, &blob, &id,
                                            0, NULL);
    size_t room = 0;
    while (code == 0 || code == more) {
        if (room - (size_t)statement->made_length < PIECE) {
            room = room * 2 + PIECE;
            statement->made = known_or_panic(realloc(statement->made, room));
        }
        unsigned short count = 0;
        code = firebird.isc_get_segment(status, &blob, &count, PIECE,
                                        statement->made + statement->made_length);
        statement->made_length += code == 0 || code == more ? count : 0;
    }
    if (code != end) {
        firebird_fails(status);
    }
    if (blob != 0) {
        (void)firebird.isc_close_blob(ignored, &blob);
    }
}

/* Writes a whole number with its scale, such as -1990 with 2 as -19.90. */
static void firebird_write_decimal(FbStatement *statement, int64_t value, int places) {
    enum { ROOM = 64 };
    uint64_t rest = value < 0 ? 0 - (uint64_t)value : (uint64_t)value;
    char text[ROOM];
    int at = ROOM;
    for (int i = 0; rest > 0 || i <= places; i++) {
        if (i == places && places > 0) {
            text[--at] = '.';
        }
        text[--at] = (char)('0' + rest % 10);
        rest /= 10;
    }
    if (value < 0) {
        text[--at] = '-';
    }
    statement->made = known_or_panic(realloc(statement->made, ROOM));
    statement->made_length = ROOM - at;
    memcpy(statement->made, text + at, (size_t)statement->made_length);
}

/* Writes a date as in 2027-01-31, a time as in 10:20:30.0000, or both. */
static void firebird_write_moment(FbStatement *statement, const FbVariable *variable) {
    enum { ROOM = 64, TICKS = 10000 };
    int type = variable->type & ~1, days = 0;
    unsigned int ticks = 0;
    if (type != FB_TIME) {
        memcpy(&days, variable->data, sizeof days);
    }
    if (type != FB_DATE) {
        memcpy(&ticks, variable->data + (type == FB_TIMESTAMP ? sizeof days : 0), sizeof ticks);
    }
    /* Day 0 is 1858-11-17. The years here start in March, so that a leap day is the last one, and
     * day 0 becomes 1 March of the year 0. An era has 400 years. No date is before the year 1. */
    int64_t day = (int64_t)days + 678881;
    int64_t era = day / 146097, of_era = day % 146097;
    int64_t year = (of_era - of_era / 1460 + of_era / 36524 - of_era / 146096) / 365;
    int64_t of_year = of_era - (365 * year + year / 4 - year / 100);
    int64_t month = (5 * of_year + 2) / 153;
    int64_t of_month = of_year - (153 * month + 2) / 5 + 1;
    month += month < 10 ? 3 : -9;
    year += era * 400 + (month <= 2);
    unsigned int seconds = ticks / TICKS;
    statement->made = known_or_panic(realloc(statement->made, ROOM));
    int length = 0;
    if (type != FB_TIME) {
        length = snprintf(statement->made, ROOM, "%04d-%02d-%02d", (int)year, (int)month,
                          (int)of_month);
    }
    if (type != FB_DATE) {
        length += snprintf(statement->made + length, (size_t)(ROOM - length),
                           "%s%02u:%02u:%02u.%04u", type == FB_TIMESTAMP ? " " : "",
                           seconds / 3600, seconds / 60 % 60, seconds % 60, ticks % TICKS);
    }
    statement->made_length = length;
}

static const char *firebird_get_bytes(void *of, int64_t column, int64_t *length) {
    FbStatement *statement = of;
    const FbVariable *variable = &statement->out->all[column];
    int type = variable->type & ~1;
    if (type == FB_VARYING) {
        unsigned short count = 0;
        memcpy(&count, variable->data, sizeof count);
        *length = count;
        return variable->data + sizeof count;
    }
    if (type == FB_TEXT) {
        *length = (unsigned short)variable->length;
        /* It is filled up with spaces, which are no part of the value. */
        while (statement->kinds[column] == DB_TEXT && *length > 0 &&
               variable->data[*length - 1] == ' ') {
            (*length)--;
        }
        return variable->data;
    }
    if (statement->made_column != column) {
        statement->made_length = 0;
        if (type == FB_BLOB) {
            firebird_read_blob(statement, variable);
        } else if (type == FB_DATE || type == FB_TIME || type == FB_TIMESTAMP) {
            firebird_write_moment(statement, variable);
        } else {
            firebird_write_decimal(statement, firebird_get_int(of, column), -variable->scale);
        }
        statement->made_column = failure == NULL ? column : -1;
    }
    *length = statement->made_length;
    return statement->made;
}

static void firebird_begin(void *handle) {
    FbConnection *connection = handle;
    if (connection->transaction != 0) {
        failure = text_of("Firebird: there is a transaction already");
        return;
    }
    connection->transaction = firebird_start(connection);
    connection->number++;
}

static void firebird_finish(void *handle, _Bool keeps) {
    FbConnection *connection = handle;
    FbStatus status[20];
    if (connection->transaction == 0) {
        failure = text_of("Firebird: there is no transaction to end");
        return;
    }
    /* If this fails, the transaction goes on. */
    FbStatus code =
        keeps ? firebird.isc_commit_transaction(status, &connection->transaction)
              : firebird.isc_rollback_transaction(status, &connection->transaction);
    if (code != 0) {
        firebird_fails(status);
        return;
    }
    connection->transaction = 0;
    connection->number++;
}

static const DbDriver firebird_driver = {
    .close = firebird_close,
    .begin = firebird_begin,
    .finish = firebird_finish,
    .prepare = firebird_prepare,
    .free_statement = firebird_free_statement,
    .places = firebird_places,
    .set_null = firebird_set_null,
    .set_int = firebird_set_int,
    .set_bool = firebird_set_bool,
    .set_float = firebird_set_float,
    .set_decimal = firebird_set_decimal,
    .set_text = firebird_set_text,
    .set_bytes = firebird_set_bytes,
    .step = firebird_next,
    .run = firebird_run,
    .columns = firebird_columns,
    .column_name = firebird_column_name,
    .kind = firebird_kind,
    .get_int = firebird_get_int,
    .get_float = firebird_get_float,
    .get_bytes = firebird_get_bytes,
};

/* `address` is as in `host/port:database`. */
int64_t isimud_rt_db_open_firebird(IsimudString *address, IsimudString *user, IsimudString *password,
                                 _Bool read_only) {
    enum { VERSION = 1, USER = 28, PASSWORD = 29, CHARSET = 48, TIMEOUT = 57, DIALECT = 63 };
    /* Whole numbers have their length first, and the smallest byte at the start. */
    char options[600] = {VERSION, CHARSET, 4, 'U', 'T', 'F', '8', DIALECT, 1, FB_DIALECT,
                         TIMEOUT, 4,       30, 0,   0,   0};
    size_t length = 16;
    if (user->length > 0) {
        length = firebird_option(options, length, USER, user);
    }
    if (length > 0 && password->length > 0) {
        length = firebird_option(options, length, PASSWORD, password);
    }
    isimud_rt_string_release(user);
    isimud_rt_string_release(password);
    if (length == 0 || address->length > INT16_MAX) {
        isimud_rt_string_release(address);
        failure = text_of("a user or password of Firebird has at most 255 bytes");
        return 0;
    }
    if (!load_firebird()) {
        isimud_rt_string_release(address);
        return 0;
    }
    FbStatus status[20];
    FbHandle handle = 0;
    FbStatus code = firebird.isc_attach_database(status, (short)address->length, address->bytes,
                                                 &handle, (short)length, options);
    memset(options, 0, sizeof options);
    if (code != 0) {
        fail_about("cannot open ", address,
                   isimud_rt_string_append(text_of(": "), firebird_reason(status)));
        return 0;
    }
    isimud_rt_string_release(address);
    FbConnection *connection = known_or_panic(calloc(1, sizeof *connection));
    connection->handle = handle;
    connection->read_only = read_only;
    return new_connection(&firebird_driver, connection);
}

/* PostgreSQL, through libpq. The numbers are those of its `libpq-fe.h` and `pg_type_d.h`. */

typedef void (*PgNotices)(void *of, const char *message);

#define POSTGRES_FUNCTIONS(F)                                                                      \
    F(void *, PQconnectdbParams, (const char *const *, const char *const *, int))                  \
    F(int, PQstatus, (const void *))                                                               \
    F(char *, PQerrorMessage, (const void *))                                                      \
    F(void, PQfinish, (void *))                                                                    \
    F(PgNotices, PQsetNoticeProcessor, (void *, PgNotices, void *))                                \
    F(void *, PQexec, (void *, const char *))                                                      \
    F(void *, PQprepare, (void *, const char *, const char *, int, const unsigned int *))          \
    F(void *, PQdescribePrepared, (void *, const char *))                                          \
    F(int, PQsendQueryPrepared,                                                                    \
      (void *, const char *, int, const char *const *, const int *, const int *, int))             \
    F(int, PQsendQueryParams,                                                                      \
      (void *, const char *, int, const unsigned int *, const char *const *, const int *,          \
       const int *, int))                                                                          \
    F(int, PQsetSingleRowMode, (void *))                                                           \
    F(void *, PQgetResult, (void *))                                                               \
    F(int, PQputCopyEnd, (void *, const char *))                                                   \
    F(int, PQgetCopyData, (void *, char **, int))                                                  \
    F(int, PQresultStatus, (const void *))                                                         \
    F(char *, PQresultErrorField, (const void *, int))                                             \
    F(char *, PQcmdStatus, (void *))                                                               \
    F(char *, PQcmdTuples, (void *))                                                               \
    F(int, PQntuples, (const void *))                                                              \
    F(int, PQnfields, (const void *))                                                              \
    F(char *, PQfname, (const void *, int))                                                        \
    F(unsigned int, PQftype, (const void *, int))                                                  \
    F(int, PQnparams, (const void *))                                                              \
    F(unsigned int, PQparamtype, (const void *, int))                                              \
    F(char *, PQgetvalue, (const void *, int, int))                                                \
    F(int, PQgetlength, (const void *, int, int))                                                  \
    F(int, PQgetisnull, (const void *, int, int))                                                  \
    F(unsigned char *, PQunescapeBytea, (const unsigned char *, size_t *))                         \
    F(void, PQfreemem, (void *))                                                                   \
    F(void, PQclear, (void *))

static struct {
    _Bool is_loaded;
#define DECLARE(result, name, parameters) result(*name) parameters;
    POSTGRES_FUNCTIONS(DECLARE)
#undef DECLARE
} postgres;

enum {
    PG_COMMAND_OK = 1,
    PG_TUPLES_OK = 2,
    PG_COPY_OUT = 3,
    PG_COPY_IN = 4,
    PG_SINGLE_TUPLE = 9,
    PG_BOOL = 16,
    PG_BYTEA = 17,
    PG_INT8 = 20,
    PG_INT2 = 21,
    PG_INT4 = 23,
    PG_OID = 26,
    PG_FLOAT4 = 700,
    PG_FLOAT8 = 701,
    PG_BPCHAR = 1042,
    PG_NUMERIC = 1700
};

/* What the server says about a statement. Those that run it again share this. */
typedef struct PgPlan {
    int64_t users;
    /* As the program wrote it, and with `$1` for the first `?`. */
    IsimudString *written;
    char *sql;
    int places;
    /* Whether it only reads, so that its rows can come one by one. The others go to their end at
     * once, as what they change counts only then. */
    _Bool only_reads;
    void *described;
} PgPlan;

typedef struct PgConnection {
    void *handle;
    /* The one whose rows are on their way. There can be only one. */
    struct PgStatement *active;
    /* What the server has as its statement without a name, or NULL. */
    PgPlan *plan;
    _Bool in_transaction, read_only;
} PgConnection;

typedef struct PgStatement {
    PgConnection *connection;
    PgPlan *plan;
    char **values;
    int *lengths, *formats;
    _Bool has_run;
    /* The rows that are being read, and which of them is next. */
    void *result;
    int row;
    /* Those that came before the program asked for them, as another statement needed the
     * connection, and why there are no more. */
    void **kept;
    size_t kept_count, kept_room, kept_at;
    IsimudString *error;
    int64_t changed;
    /* A `bytea` that was asked for last, and its column. */
    unsigned char *bytes;
    size_t bytes_length;
    int64_t bytes_column;
} PgStatement;

static _Bool load_postgres(void) {
#ifdef _WIN32
    static const char *const names[] = {
        "libpq.dll",
        "C:\\Program Files\\PostgreSQL\\18\\bin\\libpq.dll",
        "C:\\Program Files\\PostgreSQL\\17\\bin\\libpq.dll",
        "C:\\Program Files\\PostgreSQL\\16\\bin\\libpq.dll",
        "C:\\Program Files\\PostgreSQL\\15\\bin\\libpq.dll",
        "C:\\Program Files\\PostgreSQL\\14\\bin\\libpq.dll",
    };
#elif defined(__APPLE__)
    static const char *const names[] = {"libpq.5.dylib",
                                        "/opt/homebrew/opt/libpq/lib/libpq.5.dylib",
                                        "/usr/local/opt/libpq/lib/libpq.5.dylib"};
#else
    static const char *const names[] = {"libpq.so.5", "libpq.so"};
#endif
    LOCK(files_mutex);
    void *library =
        postgres.is_loaded
            ? NULL
            : load_client("ISIMUD_POSTGRES_LIBRARY", names, sizeof names / sizeof *names);
    if (library != NULL) {
        _Bool has_all = 1;
        void *found;
#define FIND(result, name, parameters)                                                             \
    found = function_in(library, #name);                                                           \
    memcpy(&postgres.name, &found, sizeof found);                                                  \
    has_all = has_all && found != NULL;
        POSTGRES_FUNCTIONS(FIND)
#undef FIND
        postgres.is_loaded = has_all;
    }
    _Bool is_loaded = postgres.is_loaded;
    UNLOCK(files_mutex);
    if (!is_loaded) {
        client_is_missing("PostgreSQL", "ISIMUD_POSTGRES_LIBRARY",
                          "install `libpq5`, `postgresql-libs` or PostgreSQL itself");
    }
    return is_loaded;
}

static void postgres_is_quiet(void *of, const char *message) {
    (void)of;
    (void)message;
}

/* A message of a server in one line. */
static IsimudString *one_line(const char *message) {
    IsimudString *text = text_of(message);
    while (text->length > 0 && strchr(" \r\n", text->bytes[text->length - 1]) != NULL) {
        text->length--;
    }
    for (int64_t i = 0; i < text->length; i++) {
        text->bytes[i] = strchr("\r\n\t", text->bytes[i]) != NULL ? ' ' : text->bytes[i];
    }
    /* Before it knows the connection, the server writes as its system does. */
    for (int64_t i = 0; !is_utf8(text->bytes, text->length) && i < text->length; i++) {
        text->bytes[i] = (unsigned char)text->bytes[i] < 128 ? text->bytes[i] : '?';
    }
    return text;
}

/* Why a result has an error. The values that the server tells about apart are left out. */
static IsimudString *postgres_error(PgConnection *connection, void *result) {
    enum { PRIMARY = 'M' };
    const char *message = result == NULL ? NULL : postgres.PQresultErrorField(result, PRIMARY);
    IsimudString *reason =
        message != NULL ? text_of(message)
                        : one_line(postgres.PQerrorMessage(connection->handle));
    return isimud_rt_string_append(text_of("PostgreSQL: "), reason);
}

static void postgres_free_plan(PgPlan *plan) {
    if (plan == NULL || --plan->users > 0) {
        return;
    }
    isimud_rt_string_release(plan->written);
    postgres.PQclear(plan->described);
    free(plan->sql);
    free(plan);
}

static void postgres_forget_plan(PgConnection *connection) {
    postgres_free_plan(connection->plan);
    connection->plan = NULL;
}

/* Runs a command as text. The server then forgets its statement without a name. */
static void *postgres_exec(PgConnection *connection, const char *sql) {
    postgres_forget_plan(connection);
    return postgres.PQexec(connection->handle, sql);
}

/* Runs a command of its own that gives no rows to anybody. Returns whether it worked. */
static _Bool postgres_command(PgConnection *connection, const char *sql) {
    void *result = postgres_exec(connection, sql);
    int status = result == NULL ? -1 : postgres.PQresultStatus(result);
    _Bool is_right = status == PG_COMMAND_OK || status == PG_TUPLES_OK;
    if (!is_right) {
        failure = postgres_error(connection, result);
    }
    postgres.PQclear(result);
    return is_right;
}

/* The next rows of the active statement, or NULL after the last ones. Then another statement can
 * run, and `error` tells what went wrong, if anything did. */
static void *postgres_receive(PgStatement *statement) {
    PgConnection *connection = statement->connection;
    void *handle = connection->handle;
    void *result;
    while ((result = postgres.PQgetResult(handle)) != NULL) {
        int status = postgres.PQresultStatus(result);
        if (status == PG_SINGLE_TUPLE ||
            (status == PG_TUPLES_OK && postgres.PQntuples(result) > 0)) {
            if (status == PG_TUPLES_OK) {
                statement->changed = strtoll(postgres.PQcmdTuples(result), NULL, 10);
            }
            return result;
        }
        if (status == PG_COPY_IN || status == PG_COPY_OUT) {
            /* It ends with an error, which is not the one to tell. */
            char *data = NULL;
            if (status == PG_COPY_IN) {
                (void)postgres.PQputCopyEnd(handle, "not supported");
            }
            while (status == PG_COPY_OUT && postgres.PQgetCopyData(handle, &data, 0) > 0) {
                postgres.PQfreemem(data);
            }
            if (statement->error == NULL) {
                statement->error = text_of(
                    "there is no support for `copy` between PostgreSQL and the program");
            }
        } else if (status == PG_COMMAND_OK || status == PG_TUPLES_OK) {
            statement->changed = strtoll(postgres.PQcmdTuples(result), NULL, 10);
        } else if (statement->error == NULL) {
            statement->error = postgres_error(connection, result);
        }
        postgres.PQclear(result);
        if (postgres.PQstatus(handle) != 0) {
            break;
        }
    }
    connection->active = NULL;
    if (connection->read_only && !connection->in_transaction) {
        /* This undoes it after an error. */
        postgres.PQclear(postgres_exec(connection, "commit"));
    }
    if (statement->error != NULL || !statement->plan->only_reads) {
        /* Tables may be others now. */
        postgres_forget_plan(connection);
    }
    return NULL;
}

/* Lets another statement run: the rows that are still to come go into memory. */
static void postgres_make_way(PgConnection *connection) {
    PgStatement *statement = connection->active;
    void *result;
    while (statement != NULL && (result = postgres_receive(statement)) != NULL) {
        if (statement->kept_count == statement->kept_room) {
            statement->kept_room = statement->kept_room * 2 + 8;
            statement->kept = known_or_panic(
                realloc(statement->kept, statement->kept_room * sizeof *statement->kept));
        }
        statement->kept[statement->kept_count++] = result;
    }
}

static void postgres_close(void *handle) {
    PgConnection *connection = handle;
    postgres_forget_plan(connection);
    /* The server undoes a transaction that did not end. */
    postgres.PQfinish(connection->handle);
    free(connection);
}

static void postgres_free_statement(void *of) {
    PgStatement *statement = of;
    PgConnection *connection = statement->connection;
    void *result;
    while (connection->active == statement && (result = postgres_receive(statement)) != NULL) {
        postgres.PQclear(result);
    }
    postgres.PQclear(statement->result);
    while (statement->kept_at < statement->kept_count) {
        postgres.PQclear(statement->kept[statement->kept_at++]);
    }
    for (int i = 0; i < statement->plan->places; i++) {
        free(statement->values[i]);
    }
    if (statement->error != NULL) {
        isimud_rt_string_release(statement->error);
    }
    postgres.PQfreemem(statement->bytes);
    postgres_free_plan(statement->plan);
    free(statement->kept);
    free(statement->values);
    free(statement->lengths);
    free(statement->formats);
    free(statement);
}

static char small_letter(char c) {
    return c >= 'A' && c <= 'Z' ? (char)(c - 'A' + 'a') : c;
}

static _Bool is_name_part(char c) {
    char small = small_letter(c);
    return (small >= 'a' && small <= 'z') || is_digit(c) || c == '_' || (unsigned char)c >= 128;
}

/* Where quotes, a comment or a word that begins at a place ends, or the place after it. */
static size_t postgres_skip(const char *text, size_t at) {
    char c = text[at];
    if (c == '-' && text[at + 1] == '-') {
        return at + strcspn(text + at, "\n");
    }
    if (c == '/' && text[at + 1] == '*') {
        int depth = 0;
        do {
            if (text[at] == '/' && text[at + 1] == '*') {
                depth++;
                at += 2;
            } else if (text[at] == '*' && text[at + 1] == '/') {
                depth--;
                at += 2;
            } else {
                at++;
            }
        } while (depth > 0 && text[at] != 0);
        return at;
    }
    if (c == '\'' || c == '"') {
        /* Only after a single `E` does `\` hide a quote. Two quotes are read as two texts. */
        _Bool has_escapes = c == '\'' && at > 0 && (text[at - 1] == 'e' || text[at - 1] == 'E') &&
                            (at == 1 || !is_name_part(text[at - 2]));
        for (at++; text[at] != 0 && text[at] != c; at++) {
            at += has_escapes && text[at] == '\\' && text[at + 1] != 0;
        }
        return at + (text[at] != 0);
    }
    if (c == '$' && !is_digit(text[at + 1])) {
        size_t end = at + 1;
        while (is_name_part(text[end])) {
            end++;
        }
        if (text[end] != '$') {
            return at + 1;
        }
        size_t length = end + 1 - at;
        for (size_t next = end + 1; text[next] != 0; next++) {
            if (strncmp(text + next, text + at, length) == 0) {
                return next + length;
            }
        }
        return strlen(text);
    }
    if (is_name_part(c)) {
        while (is_name_part(text[at]) || text[at] == '$') {
            at++;
        }
        return at;
    }
    return at + 1;
}

static _Bool is_word(const char *text, size_t length, const char *word) {
    for (size_t i = 0; i < length; i++) {
        if (small_letter(text[i]) != word[i]) {
            return 0;
        }
    }
    return word[length] == 0;
}

/* Writes `$1` for the first `?`, and so on, and finds out what the statement is. Returns NULL
 * and sets `failure` if it cannot run. */
static PgPlan *postgres_plan(const IsimudString *written) {
    enum { DIGITS = 11 };
    if (memchr(written->bytes, 0, (size_t)written->length) != NULL) {
        failure = text_of("a statement cannot contain a zero byte or be this long");
        return NULL;
    }
    size_t length = (size_t)written->length, places = 0;
    char *text = known_or_panic(malloc(length + 1));
    memcpy(text, written->bytes, length);
    text[length] = 0;
    for (size_t i = 0; i < length; i++) {
        places += text[i] == '?';
    }
    PgPlan *plan = known_or_panic(calloc(1, sizeof *plan));
    plan->users = 1;
    plan->written = text_of(text);
    plan->sql = known_or_panic(malloc(length + places * DIGITS + 1));
    /* The first two words, and whether any other changes something. */
    const char *words[2] = {"", ""};
    size_t lengths[2] = {0, 0}, words_count = 0, out = 0;
    _Bool changes = 0, is_empty = 1;
    const char *wrong = NULL;
    for (size_t at = 0; at < length;) {
        size_t end = postgres_skip(text, at);
        _Bool is_comment = (text[at] == '-' && text[at + 1] == '-') ||
                           (text[at] == '/' && text[at + 1] == '*');
        is_empty = is_empty && (is_comment || strchr(" \t\r\n\f\v;", text[at]) != NULL);
        if (text[at] == '?' && text[at + 1] == '?') {
            /* An operator of PostgreSQL. */
            plan->sql[out++] = '?';
            at += 2;
            continue;
        }
        if (text[at] == '?') {
            out += (size_t)snprintf(plan->sql + out, DIGITS + 1, "$%d", ++plan->places);
            at++;
            continue;
        }
        if (text[at] == '$' && is_digit(text[at + 1])) {
            wrong = "a value is written `?`, not `$1`";
        }
        if (is_name_part(text[at])) {
            if (words_count < 2) {
                words[words_count] = text + at;
                lengths[words_count] = end - at;
            }
            words_count++;
            static const char *const changing[] = {"insert", "update", "delete", "merge", "into"};
            for (size_t i = 0; i < sizeof changing / sizeof *changing; i++) {
                changes = changes || is_word(text + at, end - at, changing[i]);
            }
        }
        memcpy(plan->sql + out, text + at, end - at);
        out += end - at;
        at = end;
    }
    plan->sql[out] = 0;
    static const char *const reading[] = {"select", "with", "values", "table", "show"};
    for (size_t i = 0; i < sizeof reading / sizeof *reading; i++) {
        plan->only_reads =
            plan->only_reads || (!changes && is_word(words[0], lengths[0], reading[i]));
    }
    if (is_empty) {
        wrong = "there is no statement to run";
    } else if (is_word(words[0], lengths[0], "begin") || is_word(words[0], lengths[0], "start")) {
        wrong = "for a transaction, use `begin()`";
    } else if (is_word(words[0], lengths[0], "commit") || is_word(words[0], lengths[0], "end") ||
               (is_word(words[0], lengths[0], "prepare") &&
                is_word(words[1], lengths[1], "transaction"))) {
        wrong = "to end a transaction, use `commit()`";
    } else if (is_word(words[0], lengths[0], "abort") ||
               (is_word(words[0], lengths[0], "rollback") && !is_word(words[1], lengths[1], "to"))) {
        wrong = "to end a transaction, use `rollback()`";
    }
    free(text);
    if (wrong != NULL) {
        failure = text_of(wrong);
        postgres_free_plan(plan);
        return NULL;
    }
    return plan;
}

static void *postgres_prepare(void *handle, const IsimudString *sql) {
    PgConnection *connection = handle;
    postgres_make_way(connection);
    PgPlan *plan = connection->plan;
    if (plan == NULL || plan->written->length != sql->length ||
        memcmp(plan->written->bytes, sql->bytes, (size_t)sql->length) != 0) {
        postgres_forget_plan(connection);
        plan = postgres_plan(sql);
        if (plan == NULL) {
            return NULL;
        }
        void *result = postgres.PQprepare(connection->handle, "", plan->sql, 0, NULL);
        if (result != NULL && postgres.PQresultStatus(result) == PG_COMMAND_OK) {
            postgres.PQclear(result);
            result = postgres.PQdescribePrepared(connection->handle, "");
        }
        if (result == NULL || postgres.PQresultStatus(result) != PG_COMMAND_OK) {
            failure = postgres_error(connection, result);
            postgres.PQclear(result);
            postgres_free_plan(plan);
            return NULL;
        }
        plan->described = result;
        connection->plan = plan;
    }
    plan->users++;
    size_t places = (size_t)plan->places + 1;
    PgStatement *statement = known_or_panic(calloc(1, sizeof *statement));
    statement->connection = connection;
    statement->plan = plan;
    statement->values = known_or_panic(calloc(places, sizeof *statement->values));
    statement->lengths = known_or_panic(calloc(places, sizeof *statement->lengths));
    statement->formats = known_or_panic(calloc(places, sizeof *statement->formats));
    return statement;
}

static int64_t postgres_places(void *statement) {
    return ((PgStatement *)statement)->plan->places;
}

/* Values go as text, which the server reads as the type that the place has. */
static void postgres_set(PgStatement *statement, int64_t place, const char *bytes, int64_t length) {
    if (length > INT32_MAX) {
        failure = text_of("PostgreSQL takes at most 2147483647 bytes in a value");
        return;
    }
    char *copy = known_or_panic(malloc((size_t)length + 1));
    if (length > 0) {
        memcpy(copy, bytes, (size_t)length);
    }
    copy[length] = 0;
    statement->values[place - 1] = copy;
    statement->lengths[place - 1] = (int)length;
}

static unsigned int postgres_type_of(PgStatement *statement, int64_t place) {
    return postgres.PQparamtype(statement->plan->described, (int)place - 1);
}

static void postgres_set_null(void *handle, void *statement, int64_t place) {
    (void)handle;
    (void)statement;
    /* A value that is not there stands for it. */
    (void)place;
}

static void postgres_set_int(void *handle, void *statement, int64_t place, int64_t value) {
    (void)handle;
    char text[32];
    int length = snprintf(text, sizeof text, "%lld", (long long)value);
    postgres_set(statement, place, text, length);
}

static void postgres_set_bool(void *handle, void *statement, int64_t place, _Bool value) {
    unsigned int type = postgres_type_of(statement, place);
    if (type == PG_INT2 || type == PG_INT4 || type == PG_INT8 || type == PG_NUMERIC) {
        postgres_set_int(handle, statement, place, value);
        return;
    }
    postgres_set(statement, place, value ? "true" : "false", value ? 4 : 5);
}

static void postgres_set_float(void *handle, void *statement, int64_t place, double value) {
    (void)handle;
    char text[40];
    /* As few digits as say the same, so that 0.1 is also 0.1 in a `numeric`. */
    for (int digits = 15; digits <= 17; digits++) {
        snprintf(text, sizeof text, "%.*g", digits, value);
        if (strtod(text, NULL) == value) {
            break;
        }
    }
    postgres_set(statement, place, text, (int64_t)strlen(text));
}

static void postgres_set_text(void *handle, void *of, int64_t place, const IsimudString *text) {
    (void)handle;
    PgStatement *statement = of;
    if (postgres_type_of(statement, place) == PG_BYTEA) {
        /* In text, `\` would have a meaning. */
        statement->formats[place - 1] = 1;
    } else if (memchr(text->bytes, 0, (size_t)text->length) != NULL) {
        failure = text_of("PostgreSQL does not take text with a zero byte");
        return;
    }
    postgres_set(statement, place, text->bytes, text->length);
}

static void postgres_set_bytes(void *handle, void *of, int64_t place, const char *bytes,
                               int64_t length) {
    (void)handle;
    PgStatement *statement = of;
    if (postgres_type_of(statement, place) != PG_BYTEA) {
        failure = text_of("PostgreSQL takes bytes only for a `bytea`");
        return;
    }
    statement->formats[place - 1] = 1;
    postgres_set(statement, place, bytes, length);
}

/* In a transaction that only reads, `set transaction` could still allow changes until the first
 * query, so there is one. */
static const char postgres_reading[] = "begin transaction read only; select 1";

static void postgres_send(PgStatement *statement) {
    PgConnection *connection = statement->connection;
    PgPlan *plan = statement->plan;
    const char *const *values = (const char *const *)statement->values;
    statement->has_run = 1;
    postgres_make_way(connection);
    if (connection->read_only && !connection->in_transaction &&
        !postgres_command(connection, postgres_reading)) {
        return;
    }
    int is_sent;
    if (connection->plan == plan) {
        is_sent = postgres.PQsendQueryPrepared(connection->handle, "", plan->places, values,
                                               statement->lengths, statement->formats, 0);
    } else {
        /* Another one was prepared since. */
        unsigned int *types = known_or_panic(calloc((size_t)plan->places + 1, sizeof *types));
        for (int i = 0; i < plan->places; i++) {
            types[i] = postgres.PQparamtype(plan->described, i);
        }
        postgres_forget_plan(connection);
        is_sent = postgres.PQsendQueryParams(connection->handle, plan->sql, plan->places, types,
                                             values, statement->lengths, statement->formats, 0);
        free(types);
    }
    if (!is_sent) {
        failure = postgres_error(connection, NULL);
        return;
    }
    connection->active = statement;
    if (plan->only_reads) {
        (void)postgres.PQsetSingleRowMode(connection->handle);
    } else {
        postgres_make_way(connection);
        failure = statement->error;
        statement->error = NULL;
    }
}

static _Bool postgres_step(void *handle, void *of) {
    PgConnection *connection = handle;
    PgStatement *statement = of;
    statement->bytes_column = -1;
    if (!statement->has_run) {
        postgres_send(statement);
        if (failure != NULL) {
            return 0;
        }
    }
    if (statement->result != NULL && ++statement->row < postgres.PQntuples(statement->result)) {
        return 1;
    }
    postgres.PQclear(statement->result);
    statement->result = NULL;
    statement->row = 0;
    if (statement->kept_at < statement->kept_count) {
        statement->result = statement->kept[statement->kept_at++];
    } else if (connection->active == statement) {
        statement->result = postgres_receive(statement);
    }
    if (statement->result == NULL && statement->error != NULL) {
        failure = statement->error;
        statement->error = NULL;
    }
    return statement->result != NULL;
}

static int64_t postgres_run(void *handle, void *of) {
    PgStatement *statement = of;
    while (postgres_step(handle, statement)) {
    }
    /* A query tells how many rows it gave. */
    return failure != NULL || statement->plan->only_reads ? 0 : statement->changed;
}

static int64_t postgres_columns(void *statement) {
    return postgres.PQnfields(((PgStatement *)statement)->plan->described);
}

static const char *postgres_column_name(void *statement, int64_t column) {
    return postgres.PQfname(((PgStatement *)statement)->plan->described, (int)column);
}

static int64_t postgres_kind(void *of, int64_t column) {
    PgStatement *statement = of;
    if (postgres.PQgetisnull(statement->result, statement->row, (int)column)) {
        return DB_NULL;
    }
    switch (postgres.PQftype(statement->result, (int)column)) {
    case PG_BOOL:
        return DB_BOOL;
    case PG_INT2:
    case PG_INT4:
    case PG_INT8:
    case PG_OID:
        return DB_INT;
    case PG_FLOAT4:
    case PG_FLOAT8:
        return DB_FLOAT;
    case PG_NUMERIC:
        return DB_DECIMAL;
    case PG_BYTEA:
        return DB_BYTES;
    default:
        return DB_TEXT;
    }
}

static int64_t postgres_get_int(void *of, int64_t column) {
    PgStatement *statement = of;
    const char *text = postgres.PQgetvalue(statement->result, statement->row, (int)column);
    return text[0] == 't' ? 1 : strtoll(text, NULL, 10);
}

static double postgres_get_float(void *of, int64_t column) {
    PgStatement *statement = of;
    return strtod(postgres.PQgetvalue(statement->result, statement->row, (int)column), NULL);
}

static const char *postgres_get_bytes(void *of, int64_t column, int64_t *length) {
    PgStatement *statement = of;
    const char *text = postgres.PQgetvalue(statement->result, statement->row, (int)column);
    *length = postgres.PQgetlength(statement->result, statement->row, (int)column);
    unsigned int type = postgres.PQftype(statement->result, (int)column);
    /* It is filled up with spaces, which are no part of the value. */
    while (type == PG_BPCHAR && *length > 0 && text[*length - 1] == ' ') {
        (*length)--;
    }
    if (type != PG_BYTEA) {
        return text;
    }
    if (statement->bytes_column != column) {
        postgres.PQfreemem(statement->bytes);
        statement->bytes = known_or_panic(
            postgres.PQunescapeBytea((const unsigned char *)text, &statement->bytes_length));
        statement->bytes_column = column;
    }
    *length = (int64_t)statement->bytes_length;
    return (const char *)statement->bytes;
}

static void postgres_begin(void *handle) {
    PgConnection *connection = handle;
    if (connection->in_transaction) {
        failure = text_of("PostgreSQL: there is a transaction already");
        return;
    }
    postgres_make_way(connection);
    connection->in_transaction =
        postgres_command(connection, connection->read_only ? postgres_reading : "begin");
}

static void postgres_finish(void *handle, _Bool keeps) {
    PgConnection *connection = handle;
    if (!connection->in_transaction) {
        failure = text_of("PostgreSQL: there is no transaction to end");
        return;
    }
    postgres_make_way(connection);
    connection->in_transaction = 0;
    void *result = postgres_exec(connection, keeps ? "commit" : "rollback");
    if (result == NULL || postgres.PQresultStatus(result) != PG_COMMAND_OK) {
        failure = postgres_error(connection, result);
    } else if (keeps && strcmp(postgres.PQcmdStatus(result), "ROLLBACK") == 0) {
        /* The server does not call this an error. */
        failure =
            text_of("PostgreSQL: nothing was kept, as a statement of the transaction failed");
    }
    postgres.PQclear(result);
}

static const DbDriver postgres_driver = {
    .close = postgres_close,
    .begin = postgres_begin,
    .finish = postgres_finish,
    .prepare = postgres_prepare,
    .free_statement = postgres_free_statement,
    .places = postgres_places,
    .set_null = postgres_set_null,
    .set_int = postgres_set_int,
    .set_bool = postgres_set_bool,
    .set_float = postgres_set_float,
    .set_decimal = postgres_set_text,
    .set_text = postgres_set_text,
    .set_bytes = postgres_set_bytes,
    .step = postgres_step,
    .run = postgres_run,
    .columns = postgres_columns,
    .column_name = postgres_column_name,
    .kind = postgres_kind,
    .get_int = postgres_get_int,
    .get_float = postgres_get_float,
    .get_bytes = postgres_get_bytes,
};

/* An empty text leaves the choice to libpq, which has variables and files for some. */
int64_t isimud_rt_db_open_postgres(IsimudString *host, IsimudString *port, IsimudString *user,
                                 IsimudString *password, IsimudString *database, IsimudString *encryption,
                                 _Bool read_only) {
    enum { GIVEN = 6, ALL = 9 };
    IsimudString *given[GIVEN] = {host, port, user, password, database, encryption};
    const char *names[ALL] = {"host",    "port",            "user",            "password", "dbname",
                              "sslmode", "client_encoding", "connect_timeout", NULL};
    const char *values[ALL] = {NULL, NULL, NULL, NULL, NULL, NULL, "UTF8", "30", NULL};
    char *copies[GIVEN];
    _Bool is_right = 1;
    for (int i = 0; i < GIVEN; i++) {
        size_t length = (size_t)given[i]->length;
        is_right = is_right && memchr(given[i]->bytes, 0, length) == NULL;
        copies[i] = known_or_panic(calloc(1, length + 1));
        memcpy(copies[i], given[i]->bytes, length);
        values[i] = copies[i];
        if (i != 4) {
            isimud_rt_string_release(given[i]);
        }
    }
    void *handle = NULL;
    if (!is_right) {
        failure = text_of("an address cannot contain a zero byte");
    } else if (load_postgres()) {
        handle = known_or_panic(postgres.PQconnectdbParams(names, values, 0));
    }
    for (int i = 0; i < GIVEN; i++) {
        memset(copies[i], 0, strlen(copies[i]));
        free(copies[i]);
    }
    if (handle == NULL) {
        isimud_rt_string_release(database);
        return 0;
    }
    if (postgres.PQstatus(handle) != 0) {
        fail_about("cannot open ", database,
                   isimud_rt_string_append(text_of(": "),
                                         one_line(postgres.PQerrorMessage(handle))));
        postgres.PQfinish(handle);
        return 0;
    }
    isimud_rt_string_release(database);
    (void)postgres.PQsetNoticeProcessor(handle, postgres_is_quiet, NULL);
    PgConnection *connection = known_or_panic(calloc(1, sizeof *connection));
    connection->handle = handle;
    connection->read_only = read_only;
    /* What is read depends on these, and `postgres_skip` on the second one. As with the other
     * databases, a statement waits up to 5 seconds. */
    if (!postgres_command(connection, "set datestyle = 'ISO'; set standard_conforming_strings = on; "
                                      "set lock_timeout = '5s'")) {
        postgres_close(connection);
        return 0;
    }
    return new_connection(&postgres_driver, connection);
}

/* MySQL, through libmysqlclient or the library of MariaDB that works like it. The numbers and
 * structures are those of their `mysql.h`, in which both agree unless said otherwise. */

typedef struct MyBind {
    unsigned long *length;
    _Bool *is_null;
    void *buffer;
    _Bool *error;
    void *of_library[4];
    unsigned long buffer_length, offset, length_value;
    unsigned int number, pack_length;
    int type;
    _Bool error_value, is_unsigned, long_data_used, is_null_value;
    void *extension;
} MyBind;

typedef struct MyField {
    char *name, *org_name, *table, *org_table, *db, *catalog, *def;
    unsigned long length, max_length;
    unsigned int name_length, org_name_length, table_length, org_table_length, db_length,
        catalog_length, def_length, flags, decimals, charset;
    int type;
    void *extension;
} MyField;

typedef struct MyTime {
    unsigned int year, month, day, hour, minute, second;
    unsigned long micros;
    _Bool is_negative;
    int type, zone;
} MyTime;

#define MYSQL_FUNCTIONS(F)                                                                         \
    F(int, mysql_server_init, (int, char **, char **))                                             \
    F(unsigned long, mysql_get_client_version, (void))                                             \
    F(void *, mysql_init, (void *))                                                                \
    F(int, mysql_options, (void *, int, const void *))                                             \
    F(void *, mysql_real_connect,                                                                  \
      (void *, const char *, const char *, const char *, const char *, unsigned int,               \
       const char *, unsigned long))                                                               \
    F(const char *, mysql_get_ssl_cipher, (void *))                                                \
    F(void, mysql_close, (void *))                                                                 \
    F(unsigned int, mysql_errno, (void *))                                                         \
    F(const char *, mysql_error, (void *))                                                         \
    F(int, mysql_real_query, (void *, const char *, unsigned long))                                \
    F(void *, mysql_store_result, (void *))                                                        \
    F(void, mysql_free_result, (void *))                                                           \
    F(unsigned long long, mysql_affected_rows, (void *))                                           \
    F(void *, mysql_stmt_init, (void *))                                                           \
    F(int, mysql_stmt_prepare, (void *, const char *, unsigned long))                              \
    F(unsigned long, mysql_stmt_param_count, (void *))                                             \
    F(_Bool, mysql_stmt_bind_param, (void *, MyBind *))                                            \
    F(int, mysql_stmt_execute, (void *))                                                           \
    F(unsigned int, mysql_stmt_field_count, (void *))                                              \
    F(void *, mysql_stmt_result_metadata, (void *))                                                \
    F(MyField *, mysql_fetch_fields, (void *))                                                     \
    F(_Bool, mysql_stmt_bind_result, (void *, MyBind *))                                           \
    F(int, mysql_stmt_fetch, (void *))                                                             \
    F(int, mysql_stmt_fetch_column, (void *, MyBind *, unsigned int, unsigned long))               \
    F(int, mysql_stmt_store_result, (void *))                                                      \
    F(int, mysql_stmt_next_result, (void *))                                                       \
    F(_Bool, mysql_stmt_free_result, (void *))                                                     \
    F(unsigned long long, mysql_stmt_affected_rows, (void *))                                      \
    F(unsigned int, mysql_stmt_errno, (void *))                                                    \
    F(const char *, mysql_stmt_error, (void *))                                                    \
    F(_Bool, mysql_stmt_close, (void *))

static struct {
    /* Whether the library is that of MariaDB. */
    _Bool is_loaded, is_mariadb;
#define DECLARE(result, name, parameters) result(*name) parameters;
    MYSQL_FUNCTIONS(DECLARE)
#undef DECLARE
} mysql;

enum {
    MY_FLOAT = 4,
    MY_DOUBLE = 5,
    MY_NULL = 6,
    MY_TIMESTAMP = 7,
    MY_LONGLONG = 8,
    MY_INT24 = 9,
    MY_DATE = 10,
    MY_TIME = 11,
    MY_DATETIME = 12,
    MY_YEAR = 13,
    MY_BIT = 16,
    MY_JSON = 245,
    MY_DECIMAL = 246,
    MY_BLOB = 252,
    MY_STRING = 254,
    /* An error of the server or of the library. */
    MY_LOCK_TIMEOUT = 1205,
    MY_DEADLOCK = 1213,
    MY_CANNOT_PREPARE = 1295,
    MY_OTHER_COLUMNS = 2057
};

typedef struct MyColumn {
    char *name;
    int type;
    unsigned int decimals;
    _Bool is_unsigned, is_binary;
    /* Where the library puts the value of the next row. */
    char *buffer;
    unsigned long room, length;
    _Bool is_null, is_cut;
} MyColumn;

typedef struct MyCell {
    const char *bytes;
    unsigned long length;
    _Bool is_null;
} MyCell;

/* A row that came before the program asked for it. The bytes of its cells follow them. */
typedef struct MyKept {
    struct MyKept *next;
    MyCell cells[];
} MyKept;

typedef struct MyConnection {
    void *handle;
    /* The one whose rows are on their way. There can be only one. */
    struct MyStatement *active;
    /* The statement that ended last, as many run several times. */
    void *idle;
    IsimudString *idle_sql;
    /* `is_lost` once the server has undone the transaction by itself. */
    _Bool in_transaction, is_lost, read_only;
} MyConnection;

typedef struct MyStatement {
    MyConnection *connection;
    /* NULL for the few that the server runs only as text. */
    void *handle;
    IsimudString *sql;
    /* Only reads, calls a procedure, or changes no table's columns. */
    _Bool only_reads, is_call, can_be_idle, is_reused, has_run;
    int64_t places;
    MyBind *values;
    int64_t count;
    MyColumn *columns;
    MyBind *into;
    /* The row that can be read. */
    MyCell *cells, *own_cells;
    MyKept *kept, **kept_end, *current;
    IsimudString *error;
    int64_t changed;
    /* Text that was made out of a value. */
    char made[64];
} MyStatement;

static _Bool load_mysql(void) {
#ifdef _WIN32
    static const char *const names[] = {
        "libmysql.dll",
        "C:\\Program Files\\MySQL\\MySQL Server 9.5\\lib\\libmysql.dll",
        "C:\\Program Files\\MySQL\\MySQL Server 8.4\\lib\\libmysql.dll",
        "C:\\Program Files\\MySQL\\MySQL Server 8.0\\lib\\libmysql.dll",
        "libmariadb.dll",
    };
#elif defined(__APPLE__)
    static const char *const names[] = {
        "libmysqlclient.dylib",
        "/opt/homebrew/opt/mysql-client/lib/libmysqlclient.dylib",
        "/usr/local/opt/mysql-client/lib/libmysqlclient.dylib",
        "/opt/homebrew/opt/mysql/lib/libmysqlclient.dylib",
        "/usr/local/opt/mysql/lib/libmysqlclient.dylib",
        "/opt/homebrew/opt/mariadb-connector-c/lib/mariadb/libmariadb.3.dylib",
        "/usr/local/opt/mariadb-connector-c/lib/mariadb/libmariadb.3.dylib",
    };
#else
    static const char *const names[] = {"libmysqlclient.so.24", "libmysqlclient.so.21",
                                        "libmariadb.so.3", "libmysqlclient.so"};
#endif
    LOCK(files_mutex);
    void *library = mysql.is_loaded ? NULL
                                    : load_client("ISIMUD_MYSQL_LIBRARY", names,
                                                  sizeof names / sizeof *names);
    _Bool is_old = 0;
    if (library != NULL) {
        _Bool has_all = 1;
        void *found;
#define FIND(result, name, parameters)                                                             \
    found = function_in(library, #name);                                                           \
    memcpy(&mysql.name, &found, sizeof found);                                                     \
    has_all = has_all && found != NULL;
        MYSQL_FUNCTIONS(FIND)
#undef FIND
        mysql.is_mariadb = function_in(library, "mariadb_get_infov") != NULL;
        /* Before 8.0, the options had other numbers. */
        is_old = has_all && !mysql.is_mariadb && mysql.mysql_get_client_version() < 80000;
        mysql.is_loaded = has_all && !is_old && mysql.mysql_server_init(0, NULL, NULL) == 0;
    }
    _Bool is_loaded = mysql.is_loaded;
    UNLOCK(files_mutex);
    if (is_old) {
        failure = text_of("the client library of MySQL is older than 8.0");
    } else if (!is_loaded) {
        client_is_missing("MySQL", "ISIMUD_MYSQL_LIBRARY",
                          "install `libmysqlclient21`, `libmariadb3`, `mariadb-libs` or MySQL itself");
    }
    return is_loaded;
}

/* What went wrong. A deadlock undoes the whole transaction, so that what comes after it must not
 * run as if it were still there. After a lock that took too long, the driver undoes it as well. */
static IsimudString *mysql_reason(MyConnection *connection, unsigned int code, const char *message) {
    IsimudString *error = isimud_rt_string_append(text_of("MySQL: "), one_line(message));
    if (connection->in_transaction && (code == MY_DEADLOCK || code == MY_LOCK_TIMEOUT)) {
        connection->is_lost = 1;
        (void)mysql.mysql_real_query(connection->handle, "rollback", strlen("rollback"));
    }
    return error;
}

static IsimudString *mysql_statement_reason(MyStatement *statement) {
    if (mysql.mysql_stmt_errno(statement->handle) == 0) {
        /* The library of MariaDB tells only the connection about an error between rows. */
        void *handle = statement->connection->handle;
        return mysql_reason(statement->connection, mysql.mysql_errno(handle),
                            mysql.mysql_error(handle));
    }
    return mysql_reason(statement->connection, mysql.mysql_stmt_errno(statement->handle),
                        mysql.mysql_stmt_error(statement->handle));
}

/* Runs a command that gives no rows. Returns whether it worked. */
static _Bool mysql_command_of(MyConnection *connection, const char *sql, size_t length) {
    if (mysql.mysql_real_query(connection->handle, sql, (unsigned long)length) == 0) {
        return 1;
    }
    failure = mysql_reason(connection, mysql.mysql_errno(connection->handle),
                           mysql.mysql_error(connection->handle));
    return 0;
}

static _Bool mysql_command(MyConnection *connection, const char *sql) {
    return mysql_command_of(connection, sql, strlen(sql));
}

static void mysql_forget_idle(MyConnection *connection) {
    if (connection->idle != NULL) {
        (void)mysql.mysql_stmt_close(connection->idle);
        isimud_rt_string_release(connection->idle_sql);
        connection->idle = NULL;
    }
}

static void mysql_free_columns(MyStatement *statement) {
    for (int64_t i = 0; i < statement->count; i++) {
        free(statement->columns[i].name);
        free(statement->columns[i].buffer);
    }
    free(statement->columns);
    free(statement->into);
    free(statement->own_cells);
    statement->columns = NULL;
    statement->into = NULL;
    statement->own_cells = NULL;
    statement->count = 0;
}

/* Takes over what the server says about the columns of the rows. */
static void mysql_describe(MyStatement *statement) {
    enum { UNSIGNED = 32, BINARY = 63 };
    mysql_free_columns(statement);
    void *described = mysql.mysql_stmt_result_metadata(statement->handle);
    if (described == NULL) {
        return;
    }
    size_t count = mysql.mysql_stmt_field_count(statement->handle);
    const MyField *fields = mysql.mysql_fetch_fields(described);
    statement->count = (int64_t)count;
    statement->columns = known_or_panic(calloc(count + 1, sizeof *statement->columns));
    statement->into = known_or_panic(calloc(count + 1, sizeof *statement->into));
    statement->own_cells = known_or_panic(calloc(count + 1, sizeof *statement->own_cells));
    for (size_t i = 0; i < count; i++) {
        MyColumn *column = &statement->columns[i];
        const MyField *field = &fields[i];
        size_t length = strlen(field->name) + 1;
        column->name = known_or_panic(malloc(length));
        memcpy(column->name, field->name, length);
        column->type = field->type;
        column->decimals = field->decimals;
        column->is_unsigned = (field->flags & UNSIGNED) != 0;
        column->is_binary = field->charset == BINARY;
        MyBind *into = &statement->into[i];
        into->is_unsigned = column->is_unsigned;
        switch (field->type) {
        case 1: /* The whole numbers of 1, 2 and 4 bytes. */
        case 2:
        case 3:
        case MY_INT24:
        case MY_LONGLONG:
        case MY_YEAR:
            into->type = MY_LONGLONG;
            column->type = MY_LONGLONG;
            column->room = sizeof(int64_t);
            break;
        case MY_FLOAT:
            into->type = MY_FLOAT;
            column->room = sizeof(float);
            break;
        case MY_DOUBLE:
            into->type = MY_DOUBLE;
            column->room = sizeof(double);
            break;
        case MY_DATE:
        case MY_TIME:
        case MY_DATETIME:
        case MY_TIMESTAMP:
            into->type = field->type;
            /* Later versions may add to its end. */
            column->room = sizeof(MyTime) + 32;
            break;
        default:
            into->type = MY_STRING;
            column->room = 64;
            if (field->type == 0) {
                column->type = MY_DECIMAL;
            }
        }
        column->buffer = known_or_panic(calloc(1, column->room));
        into->buffer = column->buffer;
        into->buffer_length = column->room;
        into->length = &column->length;
        into->is_null = &column->is_null;
        into->error = &column->is_cut;
    }
    mysql.mysql_free_result(described);
}

/* After the last row of a statement, or an error. */
static void mysql_settle(MyStatement *statement) {
    MyConnection *connection = statement->connection;
    int more = 0;
    (void)mysql.mysql_stmt_free_result(statement->handle);
    /* A procedure can give the rows of several queries. Only the first ones are for the program. */
    while (statement->is_call && statement->error == NULL && more == 0) {
        more = mysql.mysql_stmt_next_result(statement->handle);
        if (more == 0 && mysql.mysql_stmt_field_count(statement->handle) > 0 &&
            mysql.mysql_stmt_store_result(statement->handle) != 0) {
            more = 1;
        }
        if (more > 0) {
            statement->error = mysql_statement_reason(statement);
        }
        (void)mysql.mysql_stmt_free_result(statement->handle);
    }
    connection->active = NULL;
    if (connection->read_only && !connection->in_transaction) {
        (void)mysql.mysql_real_query(connection->handle, "commit", strlen("commit"));
    }
}

/* Reads the next row of the active statement. Without one, another statement can run, and
 * `error` tells what went wrong, if anything did. */
static _Bool mysql_receive(MyStatement *statement) {
    enum { AT_END = 100, CUT = 101 };
    int status = mysql.mysql_stmt_fetch(statement->handle);
    if (status != 0 && status != CUT) {
        if (status != AT_END) {
            statement->error = mysql_statement_reason(statement);
        }
        mysql_settle(statement);
        return 0;
    }
    _Bool has_grown = 0;
    for (int64_t i = 0; i < statement->count; i++) {
        MyColumn *column = &statement->columns[i];
        MyBind *into = &statement->into[i];
        if (into->type == MY_STRING && !column->is_null && column->length > column->room) {
            /* Room for longer ones too, so that this does not happen in each row. */
            unsigned long length = column->length;
            column->room = length + length / 2;
            free(column->buffer);
            column->buffer = known_or_panic(malloc(column->room));
            into->buffer = column->buffer;
            into->buffer_length = column->room;
            has_grown = 1;
            if (mysql.mysql_stmt_fetch_column(statement->handle, into, (unsigned int)i, 0) != 0) {
                statement->error = mysql_statement_reason(statement);
                mysql_settle(statement);
                return 0;
            }
            column->length = length;
        }
        statement->own_cells[i] = (MyCell){
            .bytes = column->buffer,
            .length = into->type == MY_STRING ? column->length : column->room,
            .is_null = column->is_null,
        };
    }
    if (has_grown && mysql.mysql_stmt_bind_result(statement->handle, statement->into)) {
        statement->error = mysql_statement_reason(statement);
        mysql_settle(statement);
        return 0;
    }
    return 1;
}

/* A copy of the row that the library gave last. */
static MyKept *mysql_copy_row(const MyStatement *statement) {
    size_t count = (size_t)statement->count, size = sizeof(MyKept) + count * sizeof(MyCell);
    size_t at = size;
    for (size_t i = 0; i < count; i++) {
        size += statement->own_cells[i].is_null ? 0 : statement->own_cells[i].length;
    }
    MyKept *row = known_or_panic(malloc(size));
    row->next = NULL;
    for (size_t i = 0; i < count; i++) {
        row->cells[i] = statement->own_cells[i];
        if (!row->cells[i].is_null) {
            row->cells[i].bytes = (char *)row + at;
            memcpy((char *)row + at, statement->own_cells[i].bytes, row->cells[i].length);
            at += row->cells[i].length;
        }
    }
    return row;
}

/* Lets another statement run: the rows that are still to come go into memory. */
static void mysql_make_way(MyConnection *connection) {
    MyStatement *statement = connection->active;
    if (statement == NULL) {
        return;
    }
    if (statement->cells != NULL && statement->cells == statement->own_cells) {
        /* The program may still read the row that it has. */
        statement->current = mysql_copy_row(statement);
        statement->cells = statement->current->cells;
    }
    while (mysql_receive(statement)) {
        MyKept *row = mysql_copy_row(statement);
        *statement->kept_end = row;
        statement->kept_end = &row->next;
    }
}

static void mysql_close_connection(void *handle) {
    MyConnection *connection = handle;
    mysql_forget_idle(connection);
    /* The server undoes a transaction that did not end. */
    mysql.mysql_close(connection->handle);
    free(connection);
}

static void mysql_free_statement(void *of) {
    MyStatement *statement = of;
    MyConnection *connection = statement->connection;
    if (connection->active == statement) {
        /* This also skips the rows that nobody wants. */
        mysql_settle(statement);
    }
    if (statement->handle != NULL && statement->can_be_idle && statement->error == NULL) {
        mysql_forget_idle(connection);
        connection->idle = statement->handle;
        connection->idle_sql = statement->sql;
    } else {
        if (statement->handle != NULL) {
            (void)mysql.mysql_stmt_close(statement->handle);
        }
        isimud_rt_string_release(statement->sql);
    }
    mysql_free_columns(statement);
    free(statement->current);
    while (statement->kept != NULL) {
        MyKept *next = statement->kept->next;
        free(statement->kept);
        statement->kept = next;
    }
    for (int64_t i = 0; i < statement->places; i++) {
        free(statement->values[i].buffer);
    }
    free(statement->values);
    if (statement->error != NULL) {
        isimud_rt_string_release(statement->error);
    }
    free(statement);
}

/* Where quotes, a comment or a word that begins at a place ends, or the place after it. */
static size_t mysql_skip(const char *text, size_t at) {
    char c = text[at];
    if (c == '#' || (c == '-' && text[at + 1] == '-' && (unsigned char)text[at + 2] <= ' ')) {
        return at + strcspn(text + at, "\n");
    }
    if (c == '/' && text[at + 1] == '*') {
        if (text[at + 2] == '!') {
            /* The server runs what is in these, from the version on that can follow. */
            return at + 3 + strspn(text + at + 3, "0123456789");
        }
        const char *end = strstr(text + at + 2, "*/");
        return end == NULL ? strlen(text) : (size_t)(end - text) + 2;
    }
    if (c == '\'' || c == '"' || c == '`') {
        for (at++; text[at] != 0 && text[at] != c; at++) {
            at += c != '`' && text[at] == '\\' && text[at + 1] != 0;
        }
        return at + (text[at] != 0);
    }
    if (is_name_part(c)) {
        while (is_name_part(text[at])) {
            at++;
        }
        return at;
    }
    return at + 1;
}

static _Bool is_one_of(const char *word, const char *const *words, size_t count) {
    for (size_t i = 0; i < count; i++) {
        if (strcmp(word, words[i]) == 0) {
            return 1;
        }
    }
    return 0;
}

#define IS_ONE_OF(word, words) is_one_of(word, words, sizeof(words) / sizeof *(words))

/* Finds out what a statement does, or sets `failure` if it cannot run. */
static void mysql_look_at(MyStatement *statement, const IsimudString *sql) {
    enum { WORDS = 3, ROOM = 16 };
    const MyConnection *connection = statement->connection;
    if (memchr(sql->bytes, 0, (size_t)sql->length) != NULL || sql->length > INT32_MAX) {
        failure = text_of("a statement cannot contain a zero byte or be this long");
        return;
    }
    char *text = known_or_panic(malloc((size_t)sql->length + 1));
    memcpy(text, sql->bytes, (size_t)sql->length);
    text[sql->length] = 0;
    /* The first words, which are all that tells statements apart. */
    char words[WORDS][ROOM] = {"", "", ""};
    size_t count = 0;
    _Bool sets_autocommit = 0, is_empty = 1;
    for (size_t at = 0, end; text[at] != 0; at = end) {
        end = mysql_skip(text, at);
        _Bool is_comment = text[at] == '#' || (text[at] == '/' && text[at + 1] == '*') ||
                           (text[at] == '-' && end > at + 1);
        is_empty = is_empty && (is_comment || strchr(" \t\r\n\f\v;", text[at]) != NULL);
        if (!is_name_part(text[at])) {
            continue;
        }
        sets_autocommit = sets_autocommit || is_word(text + at, end - at, "autocommit");
        if (count < WORDS && end - at < ROOM) {
            for (size_t i = 0; i < end - at; i++) {
                words[count][i] = small_letter(text[at + i]);
            }
        }
        count++;
    }
    free(text);
    const char *first = words[0], *second = words[1];
    static const char *const reading[] = {"select",  "with",     "values", "table", "show",
                                          "explain", "describe", "desc",   "help"};
    static const char *const changing[] = {"insert", "update", "delete", "replace"};
    static const char *const ending[] = {
        "alter",  "analyze", "cache",   "change", "check",    "create",    "drop",   "flush",
        "grant",  "import",  "install", "lock",   "optimize", "rename",    "repair", "reset",
        "revoke", "start",   "stop",    "truncate", "uninstall", "unlock"};
    statement->only_reads = IS_ONE_OF(first, reading);
    statement->is_call = strcmp(first, "call") == 0;
    statement->can_be_idle = statement->only_reads || IS_ONE_OF(first, changing);
    const char *wrong = NULL;
    if (is_empty) {
        wrong = "there is no statement to run";
    } else if (strcmp(first, "begin") == 0 || strcmp(first, "xa") == 0 ||
               (strcmp(first, "start") == 0 && strcmp(second, "transaction") == 0) ||
               (strcmp(first, "set") == 0 && sets_autocommit)) {
        wrong = "for a transaction, use `begin()`";
    } else if (strcmp(first, "commit") == 0) {
        wrong = "to end a transaction, use `commit()`";
    } else if (strcmp(first, "rollback") == 0 && strcmp(second, "to") != 0 &&
               (strcmp(second, "work") != 0 || strcmp(words[2], "to") != 0)) {
        wrong = "to end a transaction, use `rollback()`";
    } else if (connection->is_lost) {
        wrong = "MySQL: the server has undone this transaction; use `rollback()` and start again";
    }
    if (wrong != NULL) {
        failure = text_of(wrong);
        return;
    }
    const char *before = NULL, *after = NULL;
    if (connection->read_only && !statement->only_reads) {
        /* Others, such as a procedure, could leave the transaction in which only reading works. */
        before = "the connection can only read, and `";
        after = "` does more";
    } else if (connection->in_transaction &&
               ((IS_ONE_OF(first, ending) && strcmp(second, "temporary") != 0) ||
                (strcmp(first, "set") == 0 && strcmp(second, "password") == 0))) {
        before = "MySQL ends a transaction at `";
        after = "`, so it cannot be part of one";
    }
    if (before != NULL) {
        failure = isimud_rt_string_append(isimud_rt_string_append(text_of(before), text_of(first)),
                                        text_of(after));
    }
}

/* Has the server prepare a statement, or leaves it for `mysql_run_text`. */
static _Bool mysql_make_ready(MyStatement *statement) {
    const IsimudString *sql = statement->sql;
    statement->handle = known_or_panic(mysql.mysql_stmt_init(statement->connection->handle));
    if (mysql.mysql_stmt_prepare(statement->handle, sql->bytes, (unsigned long)sql->length) == 0) {
        return 1;
    }
    _Bool is_text = mysql.mysql_stmt_errno(statement->handle) == MY_CANNOT_PREPARE;
    if (!is_text) {
        failure = mysql_statement_reason(statement);
    }
    (void)mysql.mysql_stmt_close(statement->handle);
    statement->handle = NULL;
    return is_text;
}

static void *mysql_prepare(void *handle, const IsimudString *sql) {
    MyConnection *connection = handle;
    mysql_make_way(connection);
    MyStatement *statement = known_or_panic(calloc(1, sizeof *statement));
    statement->connection = connection;
    statement->kept_end = &statement->kept;
    mysql_look_at(statement, sql);
    if (failure != NULL) {
        free(statement);
        return NULL;
    }
    if (!statement->can_be_idle) {
        /* Tables may be others after it. */
        mysql_forget_idle(connection);
    }
    if (connection->idle != NULL && connection->idle_sql->length == sql->length &&
        memcmp(connection->idle_sql->bytes, sql->bytes, (size_t)sql->length) == 0) {
        statement->handle = connection->idle;
        statement->sql = connection->idle_sql;
        statement->is_reused = 1;
        connection->idle = NULL;
    } else {
        statement->sql = new_string(sql->bytes, sql->length, sql->length);
        if (!mysql_make_ready(statement)) {
            isimud_rt_string_release(statement->sql);
            free(statement);
            return NULL;
        }
    }
    if (statement->handle != NULL) {
        statement->places = (int64_t)mysql.mysql_stmt_param_count(statement->handle);
        mysql_describe(statement);
    }
    statement->values =
        known_or_panic(calloc((size_t)statement->places + 1, sizeof *statement->values));
    return statement;
}

static int64_t mysql_places(void *statement) {
    return ((MyStatement *)statement)->places;
}

static void mysql_set(void *of, int64_t place, int type, const void *bytes, int64_t length) {
    MyBind *value = &((MyStatement *)of)->values[place - 1];
    if (length > INT32_MAX) {
        failure = text_of("MySQL takes at most 2147483647 bytes in a value");
        return;
    }
    value->type = type;
    value->buffer = known_or_panic(malloc((size_t)length + 1));
    if (length > 0) {
        memcpy(value->buffer, bytes, (size_t)length);
    }
    value->buffer_length = (unsigned long)length;
    value->length_value = (unsigned long)length;
}

static void mysql_set_null(void *handle, void *statement, int64_t place) {
    (void)handle;
    ((MyStatement *)statement)->values[place - 1].type = MY_NULL;
}

static void mysql_set_int(void *handle, void *statement, int64_t place, int64_t value) {
    (void)handle;
    mysql_set(statement, place, MY_LONGLONG, &value, sizeof value);
}

static void mysql_set_bool(void *handle, void *statement, int64_t place, _Bool value) {
    mysql_set_int(handle, statement, place, value);
}

static void mysql_set_float(void *handle, void *statement, int64_t place, double value) {
    (void)handle;
    if (value != value || value - value != 0) {
        failure = text_of("MySQL has only finite numbers");
        return;
    }
    mysql_set(statement, place, MY_DOUBLE, &value, sizeof value);
}

static void mysql_set_decimal(void *handle, void *statement, int64_t place,
                              const IsimudString *text) {
    (void)handle;
    mysql_set(statement, place, MY_DECIMAL, text->bytes, text->length);
}

static void mysql_set_text(void *handle, void *statement, int64_t place, const IsimudString *text) {
    (void)handle;
    mysql_set(statement, place, MY_STRING, text->bytes, text->length);
}

static void mysql_set_bytes(void *handle, void *statement, int64_t place, const char *bytes,
                            int64_t length) {
    (void)handle;
    mysql_set(statement, place, MY_BLOB, bytes, length);
}

/* The server prepares neither procedures nor savepoints, among others. */
static void mysql_run_text(MyStatement *statement) {
    MyConnection *connection = statement->connection;
    if (!mysql_command_of(connection, statement->sql->bytes, (size_t)statement->sql->length)) {
        return;
    }
    void *rows = mysql.mysql_store_result(connection->handle);
    if (rows != NULL) {
        mysql.mysql_free_result(rows);
        failure = text_of("there is no support for the rows of this statement");
        return;
    }
    statement->changed = (int64_t)mysql.mysql_affected_rows(connection->handle);
}

static void mysql_send(MyStatement *statement) {
    MyConnection *connection = statement->connection;
    statement->has_run = 1;
    mysql_make_way(connection);
    if (connection->read_only && !connection->in_transaction &&
        !mysql_command(connection, "start transaction read only")) {
        return;
    }
    if (statement->handle == NULL) {
        mysql_run_text(statement);
        return;
    }
    connection->active = statement;
    for (;;) {
        if ((statement->places == 0 ||
             !mysql.mysql_stmt_bind_param(statement->handle, statement->values)) &&
            mysql.mysql_stmt_execute(statement->handle) == 0) {
            break;
        }
        _Bool is_other = statement->is_reused && statement->only_reads &&
                         mysql.mysql_stmt_errno(statement->handle) == MY_OTHER_COLUMNS;
        if (!is_other) {
            failure = mysql_statement_reason(statement);
            statement->error = NULL;
            statement->can_be_idle = 0;
            mysql_settle(statement);
            return;
        }
        /* Somebody has changed the table since. */
        statement->is_reused = 0;
        (void)mysql.mysql_stmt_close(statement->handle);
        if (!mysql_make_ready(statement)) {
            connection->active = NULL;
            return;
        }
    }
    int64_t changed = (int64_t)mysql.mysql_stmt_affected_rows(statement->handle);
    if (mysql.mysql_stmt_field_count(statement->handle) == 0) {
        mysql_free_columns(statement);
        mysql_settle(statement);
    } else {
        /* A procedure tells its columns only now. */
        mysql_describe(statement);
        if (mysql.mysql_stmt_bind_result(statement->handle, statement->into)) {
            statement->error = mysql_statement_reason(statement);
            mysql_settle(statement);
        }
    }
    if (statement->is_call) {
        /* It runs to its end now, so that the program knows whether it worked. */
        mysql_make_way(connection);
        changed = (int64_t)mysql.mysql_stmt_affected_rows(statement->handle);
    }
    statement->changed = changed < 0 ? 0 : changed;
    failure = statement->error;
    statement->error = NULL;
}

static _Bool mysql_step(void *handle, void *of) {
    MyConnection *connection = handle;
    MyStatement *statement = of;
    if (!statement->has_run) {
        mysql_send(statement);
        if (failure != NULL) {
            return 0;
        }
    }
    free(statement->current);
    statement->current = statement->kept;
    if (statement->kept != NULL) {
        statement->kept = statement->kept->next;
        if (statement->kept == NULL) {
            statement->kept_end = &statement->kept;
        }
        statement->cells = statement->current->cells;
        return 1;
    }
    statement->cells = NULL;
    if (connection->active == statement && mysql_receive(statement)) {
        statement->cells = statement->own_cells;
        return 1;
    }
    failure = statement->error;
    if (failure != NULL) {
        statement->error = NULL;
        statement->can_be_idle = 0;
    }
    return 0;
}

static int64_t mysql_run(void *handle, void *of) {
    MyStatement *statement = of;
    while (mysql_step(handle, statement)) {
    }
    /* A query tells how many rows it gave. */
    return failure != NULL || statement->only_reads ? 0 : statement->changed;
}

static int64_t mysql_columns(void *statement) {
    return ((MyStatement *)statement)->count;
}

static const char *mysql_column_name(void *statement, int64_t column) {
    return ((MyStatement *)statement)->columns[column].name;
}

static int64_t mysql_get_int(void *of, int64_t column) {
    const MyStatement *statement = of;
    const MyCell *cell = &statement->cells[column];
    int64_t value = 0;
    if (statement->columns[column].type != MY_BIT) {
        memcpy(&value, cell->bytes, sizeof value);
        return value;
    }
    uint64_t bits = 0;
    for (unsigned long i = 0; i < cell->length; i++) {
        bits = bits << 8 | (unsigned char)cell->bytes[i];
    }
    memcpy(&value, &bits, sizeof value);
    return value;
}

static int64_t mysql_kind(void *of, int64_t at) {
    const MyStatement *statement = of;
    const MyColumn *column = &statement->columns[at];
    if (statement->cells[at].is_null) {
        return DB_NULL;
    }
    switch (column->type) {
    case MY_LONGLONG:
    case MY_BIT:
        /* Numbers that only fit without a sign are read as `decimal`. */
        return (column->is_unsigned || column->type == MY_BIT) && mysql_get_int(of, at) < 0
                   ? DB_DECIMAL
                   : DB_INT;
    case MY_FLOAT:
    case MY_DOUBLE:
        return DB_FLOAT;
    case MY_DECIMAL:
        return DB_DECIMAL;
    case MY_DATE:
    case MY_TIME:
    case MY_DATETIME:
    case MY_TIMESTAMP:
    case MY_JSON:
        return DB_TEXT;
    default:
        return column->is_binary ? DB_BYTES : DB_TEXT;
    }
}

static double mysql_get_float(void *of, int64_t column) {
    const MyStatement *statement = of;
    const char *bytes = statement->cells[column].bytes;
    if (statement->columns[column].type == MY_DOUBLE) {
        double value;
        memcpy(&value, bytes, sizeof value);
        return value;
    }
    float value;
    memcpy(&value, bytes, sizeof value);
    /* The digits that the server would show, so that 0.1 is 0.1 and not 0.10000000149011612. */
    char text[40];
    for (int digits = 6; digits <= 9; digits++) {
        snprintf(text, sizeof text, "%.*g", digits, (double)value);
        if (strtof(text, NULL) == value) {
            break;
        }
    }
    return strtod(text, NULL);
}

static const char *mysql_get_bytes(void *of, int64_t at, int64_t *length) {
    MyStatement *statement = of;
    const MyColumn *column = &statement->columns[at];
    const MyCell *cell = &statement->cells[at];
    char *made = statement->made;
    int room = (int)sizeof statement->made, count = 0;
    MyTime moment = {0};
    switch (column->type) {
    case MY_LONGLONG:
    case MY_BIT:
        *length = snprintf(made, (size_t)room, "%llu", (unsigned long long)mysql_get_int(of, at));
        return made;
    case MY_DATE:
    case MY_DATETIME:
    case MY_TIMESTAMP:
        memcpy(&moment, cell->bytes, sizeof moment);
        count = snprintf(made, (size_t)room, "%04u-%02u-%02u%s", moment.year, moment.month,
                         moment.day, column->type == MY_DATE ? "" : " ");
        moment.day = 0;
        break;
    case MY_TIME:
        memcpy(&moment, cell->bytes, sizeof moment);
        count = snprintf(made, (size_t)room, "%s", moment.is_negative ? "-" : "");
        break;
    default:
        *length = (int64_t)cell->length;
        return cell->bytes;
    }
    if (column->type != MY_DATE) {
        count += snprintf(made + count, (size_t)(room - count), "%02u:%02u:%02u",
                          moment.day * 24 + moment.hour, moment.minute, moment.second);
        /* As many digits as the column has. */
        if (column->decimals > 0 && column->decimals <= 6) {
            (void)snprintf(made + count, (size_t)(room - count), ".%06lu", moment.micros);
            count += 1 + (int)column->decimals;
        }
    }
    *length = count;
    return made;
}

static void mysql_begin(void *handle) {
    MyConnection *connection = handle;
    if (connection->in_transaction) {
        failure = text_of("MySQL: there is a transaction already");
        return;
    }
    mysql_make_way(connection);
    connection->is_lost = 0;
    connection->in_transaction = mysql_command(
        connection, connection->read_only ? "start transaction read only" : "start transaction");
}

static void mysql_finish(void *handle, _Bool keeps) {
    MyConnection *connection = handle;
    if (!connection->in_transaction) {
        failure = text_of("MySQL: there is no transaction to end");
        return;
    }
    mysql_make_way(connection);
    _Bool is_lost = connection->is_lost;
    connection->in_transaction = 0;
    connection->is_lost = 0;
    if (is_lost && keeps) {
        failure = text_of("MySQL: nothing was kept, as the server has undone the transaction");
    } else if (!is_lost) {
        (void)mysql_command(connection, keeps ? "commit" : "rollback");
    }
}

static const DbDriver mysql_driver = {
    .close = mysql_close_connection,
    .begin = mysql_begin,
    .finish = mysql_finish,
    .prepare = mysql_prepare,
    .free_statement = mysql_free_statement,
    .places = mysql_places,
    .set_null = mysql_set_null,
    .set_int = mysql_set_int,
    .set_bool = mysql_set_bool,
    .set_float = mysql_set_float,
    .set_decimal = mysql_set_decimal,
    .set_text = mysql_set_text,
    .set_bytes = mysql_set_bytes,
    .step = mysql_step,
    .run = mysql_run,
    .columns = mysql_columns,
    .column_name = mysql_column_name,
    .kind = mysql_kind,
    .get_int = mysql_get_int,
    .get_float = mysql_get_float,
    .get_bytes = mysql_get_bytes,
};

enum { MY_PREFERRED = 2, MY_REQUIRED, MY_VERIFY_CA };

/* Options of the connection. `encryption` is a number of `enum mysql_ssl_mode`. */
static void mysql_set_up(void *handle, int encryption, const char *authority) {
    enum { CONNECT_TIMEOUT = 0, CHARSET = 7, LOCAL_FILES = 8, PROTOCOL = 9, TCP = 1 };
    unsigned int seconds = 30, protocol = TCP, no = 0;
    (void)mysql.mysql_options(handle, CONNECT_TIMEOUT, &seconds);
    (void)mysql.mysql_options(handle, CHARSET, "utf8mb4");
    /* With this, a server could ask for files of the program's computer. */
    (void)mysql.mysql_options(handle, LOCAL_FILES, &no);
    /* `localhost` would be a file otherwise, which has another place on each system. */
    (void)mysql.mysql_options(handle, PROTOCOL, &protocol);
    if (mysql.is_mariadb) {
        enum { VERIFY = 21, AUTHORITY = 27, ENFORCE = 38 };
        _Bool enforces = encryption >= MY_PREFERRED, verifies = encryption >= MY_VERIFY_CA;
        (void)mysql.mysql_options(handle, ENFORCE, &enforces);
        (void)mysql.mysql_options(handle, VERIFY, &verifies);
        if (authority[0] != 0) {
            (void)mysql.mysql_options(handle, AUTHORITY, authority);
        }
    } else {
        enum { AUTHORITY = 21, MODE = 35 };
        unsigned int mode = (unsigned int)encryption;
        (void)mysql.mysql_options(handle, MODE, &mode);
        if (authority[0] != 0) {
            (void)mysql.mysql_options(handle, AUTHORITY, authority);
        }
    }
}

int64_t isimud_rt_db_open_mysql(IsimudString *host, int64_t port, IsimudString *user,
                              IsimudString *password, IsimudString *database, int64_t encryption,
                              IsimudString *authority, _Bool read_only) {
    enum { GIVEN = 5, FOUND_ROWS = 2 };
    IsimudString *given[GIVEN] = {host, user, password, authority, database};
    char *copies[GIVEN];
    _Bool is_right = 1;
    for (int i = 0; i < GIVEN; i++) {
        size_t length = (size_t)given[i]->length;
        is_right = is_right && memchr(given[i]->bytes, 0, length) == NULL;
        copies[i] = known_or_panic(calloc(1, length + 1));
        memcpy(copies[i], given[i]->bytes, length);
        if (given[i] != database) {
            isimud_rt_string_release(given[i]);
        }
    }
    IsimudString *reason = NULL;
    void *handle = NULL;
    if (!is_right) {
        failure = text_of("an address cannot contain a zero byte");
    } else if (load_mysql()) {
        handle = known_or_panic(mysql.mysql_init(NULL));
        mysql_set_up(handle, (int)encryption, copies[3]);
        /* Rows that an `update` finds count, also if they already are as it asks. */
        if (mysql.mysql_real_connect(handle, copies[0], copies[1][0] != 0 ? copies[1] : NULL,
                                     copies[2][0] != 0 ? copies[2] : NULL, copies[4],
                                     (unsigned int)port, NULL, FOUND_ROWS) == NULL) {
            reason = one_line(mysql.mysql_error(handle));
        } else if (encryption >= MY_REQUIRED && mysql.mysql_get_ssl_cipher(handle) == NULL) {
            reason = text_of("the server does not encrypt the connection");
        }
    }
    for (int i = 0; i < GIVEN; i++) {
        memset(copies[i], 0, strlen(copies[i]));
        free(copies[i]);
    }
    if (reason != NULL) {
        mysql.mysql_close(handle);
        fail_about("cannot open ", database, isimud_rt_string_append(text_of(": "), reason));
        return 0;
    }
    isimud_rt_string_release(database);
    if (handle == NULL) {
        return 0;
    }
    MyConnection *connection = known_or_panic(calloc(1, sizeof *connection));
    connection->handle = handle;
    connection->read_only = read_only;
    /* A value that does not fit must be an error, and not be cut. As with the other databases, a
     * statement waits up to 5 seconds. */
    if (!mysql_command(connection,
                       "set session sql_mode = concat_ws(',', nullif(@@sql_mode, ''), "
                       "'STRICT_TRANS_TABLES'), autocommit = 1, innodb_lock_wait_timeout = 5, "
                       "lock_wait_timeout = 5")) {
        mysql_close_connection(connection);
        return 0;
    }
    return new_connection(&mysql_driver, connection);
}

static DbConnection *connection_at(int64_t id) {
    return (DbConnection *)(intptr_t)id;
}

static DbStatement *statement_at(int64_t id) {
    return (DbStatement *)(intptr_t)id;
}

/* Frees what the driver keeps for a statement, also the rows that were not read. */
static void end_statement(DbStatement *statement) {
    if (statement->handle != NULL) {
        statement->connection->driver->free_statement(statement->handle);
        statement->handle = NULL;
    }
}

/* Databases undo what was not committed. */
void isimud_rt_db_end(int64_t id) {
    DbConnection *connection = connection_at(id);
    if (connection == NULL) {
        return;
    }
    for (DbStatement *at = connection->statements; at != NULL; at = at->next) {
        end_statement(at);
        at->connection = NULL;
    }
    connection->driver->close(connection->handle);
    free(connection);
}

/* Starts a transaction, or ends it. */
void isimud_rt_db_begin(int64_t id) {
    DbConnection *connection = connection_at(id);
    if (connection == NULL) {
        failure = text_of("the connection is closed");
        return;
    }
    connection->driver->begin(connection->handle);
}

void isimud_rt_db_finish(int64_t id, _Bool keeps) {
    DbConnection *connection = connection_at(id);
    if (connection == NULL) {
        failure = text_of("the connection is closed");
        return;
    }
    connection->driver->finish(connection->handle, keeps);
}

int64_t isimud_rt_db_prepare(int64_t id, IsimudString *sql) {
    DbConnection *connection = connection_at(id);
    if (connection == NULL) {
        isimud_rt_string_release(sql);
        failure = text_of("the connection is closed");
        return 0;
    }
    void *handle = connection->driver->prepare(connection->handle, sql);
    isimud_rt_string_release(sql);
    if (handle == NULL) {
        return 0;
    }
    DbStatement *statement = known_or_panic(calloc(1, sizeof *statement));
    statement->connection = connection;
    statement->handle = handle;
    statement->next = connection->statements;
    connection->statements = statement;
    return (int64_t)(intptr_t)statement;
}

void isimud_rt_db_free_statement(int64_t id) {
    DbStatement *statement = statement_at(id);
    if (statement == NULL) {
        return;
    }
    end_statement(statement);
    if (statement->connection != NULL) {
        DbStatement **at = &statement->connection->statements;
        while (*at != statement) {
            at = &(*at)->next;
        }
        *at = statement->next;
    }
    free(statement);
}

/* The library only asks for places and columns of a statement that has not ended. */
int64_t isimud_rt_db_places(int64_t id) {
    DbStatement *statement = statement_at(id);
    return statement->connection->driver->places(statement->handle);
}

void isimud_rt_db_set_null(int64_t id, int64_t place) {
    DbStatement *statement = statement_at(id);
    statement->connection->driver->set_null(statement->connection->handle, statement->handle,
                                            place);
}

void isimud_rt_db_set_int(int64_t id, int64_t place, int64_t value) {
    DbStatement *statement = statement_at(id);
    statement->connection->driver->set_int(statement->connection->handle, statement->handle, place,
                                           value);
}

void isimud_rt_db_set_bool(int64_t id, int64_t place, _Bool value) {
    DbStatement *statement = statement_at(id);
    statement->connection->driver->set_bool(statement->connection->handle, statement->handle,
                                            place, value);
}

/* Whether the database has exact fractions, for `set_exact`. */
_Bool isimud_rt_db_is_exact(int64_t id) {
    return statement_at(id)->connection->driver->set_decimal != NULL;
}

void isimud_rt_db_set_exact(int64_t id, int64_t place, IsimudString *digits) {
    DbStatement *statement = statement_at(id);
    statement->connection->driver->set_decimal(statement->connection->handle, statement->handle,
                                               place, digits);
    isimud_rt_string_release(digits);
}

void isimud_rt_db_set_float(int64_t id, int64_t place, double value) {
    DbStatement *statement = statement_at(id);
    statement->connection->driver->set_float(statement->connection->handle, statement->handle,
                                             place, value);
}

void isimud_rt_db_set_text(int64_t id, int64_t place, IsimudString *text) {
    DbStatement *statement = statement_at(id);
    statement->connection->driver->set_text(statement->connection->handle, statement->handle,
                                            place, text);
    isimud_rt_string_release(text);
}

void isimud_rt_db_set_bytes(int64_t id, int64_t place, const char *bytes, int64_t length) {
    DbStatement *statement = statement_at(id);
    statement->connection->driver->set_bytes(statement->connection->handle, statement->handle,
                                             place, bytes, length);
}

/* After the last row, what the driver keeps is freed at once, as it can hold up others. */
_Bool isimud_rt_db_step(int64_t id) {
    DbStatement *statement = statement_at(id);
    if (statement->connection == NULL) {
        failure = text_of("the connection is closed");
        return 0;
    }
    if (statement->handle == NULL) {
        return 0;
    }
    DbConnection *connection = statement->connection;
    _Bool has_row = connection->driver->step(connection->handle, statement->handle);
    if (!has_row) {
        end_statement(statement);
    }
    return has_row;
}

int64_t isimud_rt_db_run_all(int64_t id) {
    DbStatement *statement = statement_at(id);
    int64_t count = statement->connection->driver->run(statement->connection->handle,
                                                       statement->handle);
    end_statement(statement);
    return count;
}

/* Whether there is a row that can be read. */
_Bool isimud_rt_db_is_open(int64_t id) {
    return statement_at(id)->handle != NULL;
}

int64_t isimud_rt_db_column_count(int64_t id) {
    DbStatement *statement = statement_at(id);
    return statement->connection->driver->columns(statement->handle);
}

IsimudString *isimud_rt_db_column_name(int64_t id, int64_t column) {
    DbStatement *statement = statement_at(id);
    const char *name = statement->connection->driver->column_name(statement->handle, column);
    return text_of(name != NULL ? name : "");
}

static _Bool is_same_name(const char *name, const IsimudString *wanted) {
    for (int64_t i = 0; i < wanted->length; i++) {
        char a = name[i], b = wanted->bytes[i];
        a = a >= 'A' && a <= 'Z' ? (char)(a + 32) : a;
        b = b >= 'A' && b <= 'Z' ? (char)(b + 32) : b;
        if (a == 0 || a != b) {
            return 0;
        }
    }
    return name[wanted->length] == 0;
}

/* The position of a column, -1 if there is none, or -2 if there are several. Some databases give
 * all names in capital letters, so case does not matter. */
int64_t isimud_rt_db_find_column(int64_t id, IsimudString *name) {
    DbStatement *statement = statement_at(id);
    const DbDriver *driver = statement->connection->driver;
    int64_t count = driver->columns(statement->handle);
    int64_t found = -1;
    for (int64_t i = 0; i < count && found != -2; i++) {
        const char *other = driver->column_name(statement->handle, i);
        if (other != NULL && is_same_name(other, name)) {
            found = found == -1 ? i : -2;
        }
    }
    isimud_rt_string_release(name);
    return found;
}

int64_t isimud_rt_db_kind(int64_t id, int64_t column) {
    DbStatement *statement = statement_at(id);
    return statement->connection->driver->kind(statement->handle, column);
}

int64_t isimud_rt_db_get_int(int64_t id, int64_t column) {
    DbStatement *statement = statement_at(id);
    return statement->connection->driver->get_int(statement->handle, column);
}

double isimud_rt_db_get_float(int64_t id, int64_t column) {
    DbStatement *statement = statement_at(id);
    return statement->connection->driver->get_float(statement->handle, column);
}

IsimudString *isimud_rt_db_get_text(int64_t id, int64_t column) {
    DbStatement *statement = statement_at(id);
    int64_t length = 0;
    const char *bytes =
        statement->connection->driver->get_bytes(statement->handle, column, &length);
    if (failure != NULL) {
        return NULL;
    }
    if (!is_utf8(length == 0 ? "" : bytes, length)) {
        failure = text_of("text that is not UTF-8");
        return NULL;
    }
    return new_string(length == 0 ? "" : bytes, length, length);
}

int64_t isimud_rt_db_size(int64_t id, int64_t column) {
    DbStatement *statement = statement_at(id);
    int64_t length = 0;
    (void)statement->connection->driver->get_bytes(statement->handle, column, &length);
    return length;
}

void isimud_rt_db_copy_bytes(int64_t id, int64_t column, char *into, int64_t room) {
    DbStatement *statement = statement_at(id);
    int64_t length = 0;
    const char *bytes =
        statement->connection->driver->get_bytes(statement->handle, column, &length);
    if (length > 0 && room > 0) {
        memcpy(into, bytes, (size_t)(length < room ? length : room));
    }
}

/* What has to end before the program does. */
static void (*at_finish)(void) = NULL;

/* The functions of `std.python` and `std.javascript`, declared in library/std/python.imud and
 * library/std/javascript.imud. Each language runs in a process of its own, since many installations
 * have no library that a program could load. Both send each other messages: 8 bytes with a length,
 * and then so many bytes, in the order of the processor. The language only ever answers. */

static const char PYTHON_BRIDGE[] =
    "import sys, os, struct, operator, builtins, importlib, signal, traceback, collections.abc\n"
    "from array import array\n"
    "from decimal import Decimal\n"
    "if os.name == 'nt':\n"
    "    import msvcrt\n"
    "    source = msvcrt.open_osfhandle(int(sys.argv[1]), os.O_RDONLY | os.O_BINARY)\n"
    "    target = msvcrt.open_osfhandle(int(sys.argv[2]), os.O_BINARY)\n"
    "else:\n"
    "    source = target = int(sys.argv[1])\n"
    "    signal.signal(signal.SIGINT, signal.SIG_DFL)\n"
    "os.set_inheritable(source, False)\n"
    "os.set_inheritable(target, False)\n"
    "sys.argv = ['']\n"
    "reader = open(source, 'rb', closefd=False)\n"
    "objects = {}\n"
    "last = 0\n"
    "trace = ''\n"
    "space = {'__name__': '__main__', '__builtins__': builtins}\n"
    "whole = struct.Struct('=q')\n"
    "size_of = struct.Struct('=Q')\n"
    "real = struct.Struct('=d')\n"
    "\n"
    "def send(parts):\n"
    "    data = b''.join(parts)\n"
    "    data = memoryview(size_of.pack(len(data)) + data)\n"
    "    while data:\n"
    "        data = data[os.write(target, data[:1 << 30]):]\n"
    "\n"
    "def reader_of(data):\n"
    "    'Gives a function that reads the next value of a message, and one for its numbers.'\n"
    "    at = 0\n"
    "    integer, float_, natural = whole.unpack_from, real.unpack_from, size_of.unpack_from\n"
    "    def size():\n"
    "        nonlocal at\n"
    "        at += 8\n"
    "        return natural(data, at - 8)[0]\n"
    "    def take(count):\n"
    "        nonlocal at\n"
    "        at += count\n"
    "        return data[at - count:at]\n"
    "    def value():\n"
    "        nonlocal at\n"
    "        tag = data[at]\n"
    "        at += 1\n"
    "        if tag == 73:\n"
    "            at += 8\n"
    "            return integer(data, at - 8)[0]\n"
    "        if tag == 79:\n"
    "            at += 8\n"
    "            return objects[natural(data, at - 8)[0]]\n"
    "        if tag == 83:\n"
    "            start = at + 8\n"
    "            at = start + natural(data, at)[0]\n"
    "            return data[start:at].decode()\n"
    "        if tag == 76:\n"
    "            at += 8\n"
    "            return [value() for _ in range(natural(data, at - 8)[0])]\n"
    "        if tag == 68:\n"
    "            at += 8\n"
    "            return float_(data, at - 8)[0]\n"
    "        if tag == 78: return None\n"
    "        if tag == 84: return True\n"
    "        if tag == 70: return False\n"
    "        if tag == 85: return tuple([value() for _ in range(size())])\n"
    "        if tag == 77: return {value(): value() for _ in range(size())}\n"
    "        if tag == 65:\n"
    "            code = take(1).decode()\n"
    "            if code == '?': return [part != 0 for part in take(size())]\n"
    "            items = array(code)\n"
    "            items.frombytes(take(size() * items.itemsize))\n"
    "            return items.tolist()\n"
    "        if tag == 74: return int.from_bytes(take(16), sys.byteorder, signed=True)\n"
    "        if tag == 75: return int.from_bytes(take(16), sys.byteorder)\n"
    "        return Decimal(take(size()).decode())\n"
    "    return value, size\n"
    "\n"
    "def answer(value):\n"
    "    global last\n"
    "    kind = type(value)\n"
    "    if value is None: return [b'N']\n"
    "    if kind is bool: return [b'T' if value else b'F']\n"
    "    if kind is int and -1 << 63 <= value < 1 << 63: return [b'I', whole.pack(value)]\n"
    "    if kind is float: return [b'D', real.pack(value)]\n"
    "    if kind is str and len(value) < 1 << 16:\n"
    "        try: return [b'S', value.encode()]\n"
    "        except UnicodeEncodeError: pass\n"
    "    last += 1\n"
    "    objects[last] = value\n"
    "    return [b'O', size_of.pack(last)]\n"
    "\n"
    "def wrong(wanted, value):\n"
    "    raise TypeError(f'expected {wanted}, found {type(value).__name__}')\n"
    "\n"
    "SIGNED = {1: 'b', 2: 'h', 4: 'i', 8: 'q'}\n"
    "REAL = {4: 'f', 8: 'd'}\n"
    "\n"
    "def code_of(kind, size):\n"
    "    code = (REAL if kind == 'f' else SIGNED).get(size)\n"
    "    return code.upper() if code and kind == 'u' else code\n"
    "\n"
    "def integer(value, kind, size):\n"
    "    if isinstance(value, bool) or not hasattr(type(value), '__index__'):\n"
    "        wrong('a whole number', value)\n"
    "    value = operator.index(value)\n"
    "    try: return value.to_bytes(size, sys.byteorder, signed=kind == 'i')\n"
    "    except OverflowError: raise OverflowError(f'{value} does not fit in {kind}{size * 8}') "
    "from None\n"
    "\n"
    "def number(value):\n"
    "    if isinstance(value, bool) or not hasattr(type(value), '__float__') and not hasattr(\n"
    "            type(value), '__index__'):\n"
    "        wrong('a number', value)\n"
    "    return float(value)\n"
    "\n"
    "def text(value):\n"
    "    if not isinstance(value, str): wrong('a text', value)\n"
    "    data = value.encode()\n"
    "    return size_of.pack(len(data)) + data\n"
    "\n"
    "def numbers(value, kind, size):\n"
    "    'The bytes of numbers side by side, without looking at each. None if that cannot be.'\n"
    "    code = code_of(kind, size)\n"
    "    if not code: return None\n"
    "    try: view = memoryview(value)\n"
    "    except TypeError: view = None\n"
    "    if view is not None:\n"
    "        kinds = {'i': 'bhilq', 'u': 'BHILQ', 'f': 'fd'}[kind]\n"
    "        if view.ndim == 1 and view.itemsize == size and view.format in tuple(kinds):\n"
    "            return view.tobytes(), len(view)\n"
    "        return None\n"
    "    if type(value) not in (list, tuple): return None\n"
    "    allowed = {float, int} if kind == 'f' else {int}\n"
    "    if not set(map(type, value)) <= allowed: return None\n"
    "    try: return array(code, value).tobytes(), len(value)\n"
    "    except OverflowError: return None\n"
    "\n"
    "def write(spec, value, parts):\n"
    "    'Adds a value as the program wants it. `spec` is read from its start.'\n"
    "    kind = next(spec)\n"
    "    if kind in 'iuf':\n"
    "        size = ord(next(spec))\n"
    "        if kind != 'f': parts.append(integer(value, kind, size))\n"
    "        else: parts.append(struct.pack('=' + REAL[size], number(value)))\n"
    "    elif kind == 'b':\n"
    "        if not isinstance(value, bool) and type(value).__name__ not in ('bool_', 'bool'):\n"
    "            wrong('True or False', value)\n"
    "        parts.append(b'\\1' if value else b'\\0')\n"
    "    elif kind == 's': parts.append(text(value))\n"
    "    elif kind == 'c':\n"
    "        if not isinstance(value, str) or len(value) != 1: wrong('a single character', value)\n"
    "        parts.append(struct.pack('=I', ord(value)))\n"
    "    elif kind == 'd':\n"
    "        if isinstance(value, bool) or not isinstance(value, (int, Decimal)):\n"
    "            wrong('a Decimal', value)\n"
    "        parts.append(text(format(value, 'f') if isinstance(value, Decimal) else str(value)))\n"
    "    elif kind == 'o': parts.extend(kept(value))\n"
    "    elif kind == 'l':\n"
    "        rest = list(spec)\n"
    "        if isinstance(value, (str, collections.abc.Mapping)): wrong('a list', value)\n"
    "        plain = numbers(value, rest[0], ord(rest[1])) if rest[0] in 'iuf' else None\n"
    "        if plain:\n"
    "            parts += [size_of.pack(plain[1]), plain[0]]\n"
    "            return\n"
    "        if hasattr(value, 'tolist'): value = value.tolist()\n"
    "        try: value = list(value)\n"
    "        except TypeError: wrong('a list', value)\n"
    "        plain = numbers(value, rest[0], ord(rest[1])) if rest[0] in 'iuf' else None\n"
    "        parts.append(size_of.pack(len(value)))\n"
    "        if plain:\n"
    "            parts.append(plain[0])\n"
    "            return\n"
    "        for item in value: write(iter(rest), item, parts)\n"
    "    elif kind == 'm':\n"
    "        if not isinstance(value, collections.abc.Mapping): wrong('a dict', value)\n"
    "        specs = [list(part) for part in split(spec, 2)]\n"
    "        parts.append(size_of.pack(len(value)))\n"
    "        for pair in list(value.items()):\n"
    "            for part, item in zip(specs, pair): write(iter(part), item, parts)\n"
    "    else:\n"
    "        count = ord(next(spec))\n"
    "        if isinstance(value, (str, collections.abc.Mapping)): wrong('a tuple', value)\n"
    "        try: value = list(value)\n"
    "        except TypeError: wrong('a tuple', value)\n"
    "        if len(value) != count:\n"
    "            raise ValueError(f'expected {count} values, found {len(value)}')\n"
    "        for part, item in zip(split(spec, count), value): write(iter(part), item, parts)\n"
    "\n"
    "def one(spec):\n"
    "    'Takes the description of a single type.'\n"
    "    kind = next(spec)\n"
    "    if kind in 'iuf': return [kind, next(spec)]\n"
    "    if kind == 'l': return [kind] + one(spec)\n"
    "    if kind == 'm': return [kind] + one(spec) + one(spec)\n"
    "    if kind != 't': return [kind]\n"
    "    count = next(spec)\n"
    "    return [kind, count] + [part for _ in range(ord(count)) for part in one(spec)]\n"
    "\n"
    "def split(spec, count):\n"
    "    return [one(spec) for _ in range(count)]\n"
    "\n"
    "def kept(value):\n"
    "    global last\n"
    "    last += 1\n"
    "    objects[last] = value\n"
    "    return [size_of.pack(last)]\n"
    "\n"
    "def call(function, names, *values):\n"
    "    if not names: return function(*values)\n"
    "    first = len(values) - len(names)\n"
    "    return function(*values[:first], **dict(zip(names, values[first:])))\n"
    "\n"
    "def equal(left, right):\n"
    "    return left is right if left is None or right is None else left == right\n"
    "\n"
    "def differ(left, right):\n"
    "    return left is not right if left is None or right is None else left != right\n"
    "\n"
    "END = object()\n"
    "\n"
    "def unpack(value, count):\n"
    "    values = tuple(value)\n"
    "    if len(values) != count:\n"
    "        raise ValueError(f'expected {count} values, found {len(values)}')\n"
    "    return values\n"
    "\n"
    "def execute(code):\n"
    "    exec(compile(code, '<isimud>', 'exec'), space)\n"
    "\n"
    "actions = {\n"
    "    'load': importlib.import_module, 'get': getattr, 'set': setattr, 'call': call,\n"
    "    'method': lambda value, name, names, *rest: call(getattr(value, name), names, *rest),\n"
    "    'item': operator.getitem, 'set_item': operator.setitem, 'has': operator.contains,\n"
    "    'part': lambda value, start, end, step: value[slice(start, end, step)],\n"
    "    'value': lambda value: value, 'text': str, 'truth': bool, 'length': len,\n"
    "    'iterate': iter, 'next': lambda value: next(value, END), 'unpack': unpack,\n"
    "    'builtin': lambda name, *values: getattr(builtins, name)(*values),\n"
    "    'evaluate': lambda code: eval(code.strip(), space), 'run': execute,\n"
    "    'version': lambda: sys.version.split()[0], 'traceback': lambda: trace,\n"
    "    'neg': operator.neg, '~': operator.invert, '==': equal, '!=': differ,\n"
    "    '<': operator.lt, '<=': operator.le, '>': operator.gt, '>=': operator.ge,\n"
    "    '+': operator.add, '-': operator.sub, '*': operator.mul, '/': operator.truediv,\n"
    "    '//': operator.floordiv, '%': operator.mod, '**': operator.pow, '&': operator.and_,\n"
    "    '|': operator.or_, '^': operator.xor, '<<': operator.lshift, '>>': operator.rshift,\n"
    "    '+=': operator.iadd, '-=': operator.isub, '*=': operator.imul,\n"
    "    '/=': operator.itruediv, '//=': operator.ifloordiv, '%=': operator.imod,\n"
    "    '**=': operator.ipow, '&=': operator.iand, '|=': operator.ior, '^=': operator.ixor,\n"
    "    '<<=': operator.ilshift, '>>=': operator.irshift,\n"
    "}\n"
    "\n"
    "send([b'A'])\n"
    "while True:\n"
    "    size = reader.read(8)\n"
    "    if len(size) < 8: break\n"
    "    next_value, next_size = reader_of(reader.read(size_of.unpack(size)[0]))\n"
    "    for _ in range(next_size()): objects.pop(next_size(), None)\n"
    "    value = values = None\n"
    "    try:\n"
    "        action = next_value()\n"
    "        values = next_value()\n"
    "        if action == 'read':\n"
    "            result = [b'R']\n"
    "            write(iter(values[1]), values[0], result)\n"
    "        else:\n"
    "            value = actions[action](*values)\n"
    "            result = [b'Z'] if value is END else answer(value)\n"
    "    except BaseException as error:\n"
    "        trace = traceback.format_exc()\n"
    "        try: words = str(error)\n"
    "        except Exception: words = ''\n"
    "        name = type(error).__name__\n"
    "        words = f'{name}: {words}' if words else name\n"
    "        result = [b'E', words.encode(errors='replace')]\n"
    "        del error\n"
    "    del next_value, next_size, value, values\n"
    "    try: sys.stdout.flush()\n"
    "    except Exception: pass\n"
    "    send(result)\n"
    "    del result\n";

static const char JAVASCRIPT_BRIDGE[] =
    "'use strict';\n"
    "const fs = require('fs'), os = require('os'), path = require('path'), tty = require('tty');\n"
    "const util = require('util'), vm = require('vm'), { Writable } = require('stream');\n"
    "const { pathToFileURL } = require('url'), { createRequire } = require('module');\n"
    "if (parseInt(process.versions.node) < 20) process.exit(1);\n"
    "const SOURCE = 3, TARGET = process.platform === 'win32' ? 4 : 3;\n"
    "const LITTLE = os.endianness() === 'LE', HIGH = 2 ** 32;\n"
    "const objects = new Map(), END = Symbol('end');\n"
    "let last = 0, trace = '';\n"
    "\n"
    "function writeAll(file, data) {\n"
    "  while (data.length > 0) {\n"
    "    try { data = data.subarray(fs.writeSync(file, data)); }\n"
    "    catch (error) { if (error.code !== 'EAGAIN') throw error; }\n"
    "  }\n"
    "}\n"
    "\n"
    "// Those of Node change how the program itself writes, and can keep back what they "
    "were given.\n"
    "function screen(file) {\n"
    "  const stream = new Writable({\n"
    "    decodeStrings: true,\n"
    "    write(data, encoding, done) {\n"
    "      try { writeAll(file, data); done(); } catch (error) { done(error); }\n"
    "    },\n"
    "  });\n"
    "  stream.fd = file;\n"
    "  stream.isTTY = tty.isatty(file);\n"
    "  stream.getColorDepth = tty.WriteStream.prototype.getColorDepth;\n"
    "  stream.hasColors = tty.WriteStream.prototype.hasColors;\n"
    "  return stream;\n"
    "}\n"
    "for (const [name, file] of [['stdout', 1], ['stderr', 2]]) {\n"
    "  Object.defineProperty(process, name, { value: screen(file), configurable: true });\n"
    "}\n"
    "\n"
    "let room = Buffer.allocUnsafeSlow(1 << 16);\n"
    "function receive() {\n"
    "  let got = 0, wanted = 8;\n"
    "  while (got < wanted) {\n"
    "    let count = 0;\n"
    "    try { count = fs.readSync(SOURCE, room, got, Math.min(room.length - got, 1 << 30)); }\n"
    "    catch (error) { if (error.code === 'EINTR') continue; }\n"
    "    if (count === 0) return null;\n"
    "    got += count;\n"
    "    if (wanted === 8 && got >= 8) {\n"
    "      wanted += Number(LITTLE ? room.readBigUInt64LE() : room.readBigUInt64BE());\n"
    "      if (wanted > room.length) {\n"
    "        const more = Buffer.allocUnsafeSlow(wanted);\n"
    "        room.copy(more, 0, 0, got);\n"
    "        room = more;\n"
    "      }\n"
    "    }\n"
    "  }\n"
    "  const data = room.subarray(8, got);\n"
    "  if (room.length > 1 << 20) room = Buffer.allocUnsafeSlow(1 << 16);\n"
    "  return data;\n"
    "}\n"
    "\n"
    "class Message {\n"
    "  constructor() { this.data = Buffer.allocUnsafeSlow(256); this.start(8); this.length = 8; }\n"
    "  start() { this.view = new DataView(this.data.buffer); }\n"
    "  need(count) {\n"
    "    const at = this.length;\n"
    "    this.length += count;\n"
    "    if (this.length > this.data.length) {\n"
    "      const more = Buffer.allocUnsafeSlow(Math.max(this.length, this.data.length * 2));\n"
    "      this.data.copy(more, 0, 0, at);\n"
    "      this.data = more;\n"
    "      this.start();\n"
    "    }\n"
    "    return at;\n"
    "  }\n"
    "  tag(letter) {\n"
    "    const at = this.need(1);\n"
    "    this.data[at] = letter.charCodeAt(0);\n"
    "    return this;\n"
    "  }\n"
    "  size(value) { this.whole(value); }\n"
    "  // An integer that a number has exactly, in 8 bytes.\n"
    "  whole(value) {\n"
    "    const at = this.need(8), high = Math.floor(value / HIGH);\n"
    "    this.view.setInt32(at + (LITTLE ? 4 : 0), high, LITTLE);\n"
    "    this.view.setUint32(at + (LITTLE ? 0 : 4), value - high * HIGH, LITTLE);\n"
    "    return this;\n"
    "  }\n"
    "  real(value) { this.view.setFloat64(this.need(8), value, LITTLE); return this; }\n"
    "  bytes(data) { const at = this.need(data.length); this.data.set(data, at); return this; }\n"
    "  text(value) {\n"
    "    const data = Buffer.from(value);\n"
    "    this.size(data.length);\n"
    "    return this.bytes(data);\n"
    "  }\n"
    "  send() {\n"
    "    const size = this.length - 8;\n"
    "    this.length = 0;\n"
    "    this.size(size);\n"
    "    writeAll(TARGET, this.data.subarray(0, size + 8));\n"
    "  }\n"
    "}\n"
    "\n"
    "const exact = (value) => (Number.isSafeInteger(Number(value)) ? Number(value) : value);\n"
    "\n"
    "function readerOf(data) {\n"
    "  const view = new DataView(data.buffer, data.byteOffset, data.length);\n"
    "  let at = 0;\n"
    "  const wholeAt = (i) => {\n"
    "    const high = view.getInt32(i + (LITTLE ? 4 : 0), LITTLE);\n"
    "    const value = high * HIGH + view.getUint32(i + (LITTLE ? 0 : 4), LITTLE);\n"
    "    return Number.isSafeInteger(value) ? value : view.getBigInt64(i, LITTLE);\n"
    "  };\n"
    "  const whole = () => { at += 8; return wholeAt(at - 8); };\n"
    "  const real = () => { at += 8; return view.getFloat64(at - 8, LITTLE); };\n"
    "  const text = () => {\n"
    "    const size = whole();\n"
    "    at += size;\n"
    "    return data.toString('utf8', at - size, at);\n"
    "  };\n"
    "  const wide = (isSigned) => {\n"
    "    at += 16;\n"
    "    const ends = [view.getBigUint64(at - 16, LITTLE), view.getBigUint64(at - 8, LITTLE)];\n"
    "    if (LITTLE) ends.reverse();\n"
    "    const value = (ends[0] << 64n) | ends[1];\n"
    "    return exact(isSigned ? BigInt.asIntN(128, value) : value);\n"
    "  };\n"
    "  const ARRAYS = {\n"
    "    '?': [1, (i) => view.getUint8(i) !== 0],\n"
    "    b: [1, (i) => view.getInt8(i)], B: [1, (i) => view.getUint8(i)],\n"
    "    h: [2, (i) => view.getInt16(i, LITTLE)], H: [2, (i) => view.getUint16(i, LITTLE)],\n"
    "    i: [4, (i) => view.getInt32(i, LITTLE)], I: [4, (i) => view.getUint32(i, LITTLE)],\n"
    "    q: [8, (i) => wholeAt(i)], Q: [8, (i) => exact(view.getBigUint64(i, LITTLE))],\n"
    "    f: [4, (i) => view.getFloat32(i, LITTLE)], d: [8, (i) => view.getFloat64(i, LITTLE)],\n"
    "  };\n"
    "  const many = (read) => {\n"
    "    const items = [];\n"
    "    for (let left = whole(); left > 0; left--) items.push(read());\n"
    "    return items;\n"
    "  };\n"
    "  const value = () => {\n"
    "    const tag = String.fromCharCode(data[at++]);\n"
    "    switch (tag) {\n"
    "      case 'I': return whole();\n"
    "      case 'O': return objects.get(whole());\n"
    "      case 'S': return text();\n"
    "      case 'L': case 'U': return many(value);\n"
    "      case 'D': return real();\n"
    "      case 'N': return null;\n"
    "      case 'V': return undefined;\n"
    "      case 'T': return true;\n"
    "      case 'F': return false;\n"
    "      case 'J': return wide(true);\n"
    "      case 'K': return wide(false);\n"
    "      case 'M': {\n"
    "        const pairs = many(() => [value(), value()]);\n"
    "        const isPlain = pairs.every((pair) => typeof pair[0] === 'string');\n"
    "        return isPlain ? Object.fromEntries(pairs) : new Map(pairs);\n"
    "      }\n"
    "      default: {\n"
    "        const [size, read] = ARRAYS[String.fromCharCode(data[at++])], count = whole();\n"
    "        const items = new Array(count), start = at;\n"
    "        for (let i = 0; i < count; i++) items[i] = read(start + i * size);\n"
    "        at = start + count * size;\n"
    "        return items;\n"
    "      }\n"
    "    }\n"
    "  };\n"
    "  return { value, whole };\n"
    "}\n"
    "\n"
    "function keep(value) { objects.set(++last, value); return last; }\n"
    "\n"
    "const isWhole = (text) => !/\\p{Surrogate}/u.test(text);\n"
    "\n"
    "function answer(value, to) {\n"
    "  if (value === undefined) return to.tag('V');\n"
    "  if (value === null) return to.tag('N');\n"
    "  if (typeof value === 'boolean') return to.tag(value ? 'T' : 'F');\n"
    "  if (typeof value === 'number') {\n"
    "    const isInteger = Number.isSafeInteger(value) && !Object.is(value, -0);\n"
    "    return isInteger ? to.tag('I').whole(value) : to.tag('D').real(value);\n"
    "  }\n"
    "  if (typeof value === 'string' && value.length < 1 << 16 && isWhole(value)) {\n"
    "    return to.tag('S').bytes(Buffer.from(value));\n"
    "  }\n"
    "  // Whoever waits for it later hears of its failure, so Node does not have to end.\n"
    "  if (util.types.isPromise(value)) value.catch(() => {});\n"
    "  return to.tag('O').whole(keep(value));\n"
    "}\n"
    "\n"
    "function nameOf(value) {\n"
    "  if (value === null) return 'null';\n"
    "  if (typeof value !== 'object') return typeof value;\n"
    "  return value.constructor?.name || 'object';\n"
    "}\n"
    "\n"
    "function wrong(wanted, value) {\n"
    "  const help = util.types.isPromise(value) ? '; `await` gives its result' : '';\n"
    "  throw new TypeError(`expected ${wanted}, found ${nameOf(value)}${help}`);\n"
    "}\n"
    "\n"
    "const isObject = (value) => value !== null && typeof value === 'object';\n"
    "const isFunction = (value) => typeof value === 'function';\n"
    "const isIterable = (value) => isObject(value) && isFunction(value[Symbol.iterator]);\n"
    "const isNumber = (value) => typeof value === 'number' || typeof value === 'bigint';\n"
    "\n"
    "function integer(value, kind, size, to) {\n"
    "  if (typeof value === 'number' && !Number.isInteger(value)) {\n"
    "    throw new TypeError(`expected a whole number, found ${value}`);\n"
    "  }\n"
    "  if (!isNumber(value)) wrong('a whole number', value);\n"
    "  const bits = size * 8, big = BigInt(value);\n"
    "  const cut = kind === 'i' ? BigInt.asIntN(bits, big) : BigInt.asUintN(bits, big);\n"
    "  if (cut !== big) throw new RangeError(`${value} does not fit in ${kind}${bits}`);\n"
    "  const at = to.need(size), low = BigInt.asUintN(64, big);\n"
    "  if (size === 16) {\n"
    "    to.view.setBigUint64(at + (LITTLE ? 0 : 8), low, LITTLE);\n"
    "    to.view.setBigInt64(at + (LITTLE ? 8 : 0), BigInt.asIntN(64, big >> 64n), LITTLE);\n"
    "  } else if (size === 8) to.view.setBigUint64(at, low, LITTLE);\n"
    "  else if (size === 4) to.view.setUint32(at, Number(BigInt.asUintN(32, big)), LITTLE);\n"
    "  else if (size === 2) to.view.setUint16(at, Number(BigInt.asUintN(16, big)), LITTLE);\n"
    "  else to.view.setUint8(at, Number(BigInt.asUintN(8, big)));\n"
    "}\n"
    "\n"
    "// Adds a value as the program wants it. `spec` goes through the letters of its type.\n"
    "function write(spec, value, to) {\n"
    "  const kind = spec.next().value;\n"
    "  switch (kind) {\n"
    "    case 'i': case 'u': integer(value, kind, spec.next().value.charCodeAt(0), to); break;\n"
    "    case 'f': {\n"
    "      const size = spec.next().value.charCodeAt(0);\n"
    "      if (!isNumber(value)) wrong('a number', value);\n"
    "      if (size === 8) to.real(Number(value));\n"
    "      else to.view.setFloat32(to.need(4), Number(value), LITTLE);\n"
    "      break;\n"
    "    }\n"
    "    case 'b':\n"
    "      if (typeof value !== 'boolean') wrong('true or false', value);\n"
    "      to.data[to.need(1)] = value ? 1 : 0;\n"
    "      break;\n"
    "    case 's':\n"
    "      if (typeof value !== 'string') wrong('a text', value);\n"
    "      if (!isWhole(value)) throw new TypeError('the text has half of a character');\n"
    "      to.text(value);\n"
    "      break;\n"
    "    case 'c':\n"
    "      if (typeof value !== 'string' || [...value].length !== 1 || !isWhole(value)) {\n"
    "        wrong('a single character', value);\n"
    "      }\n"
    "      to.view.setUint32(to.need(4), value.codePointAt(0), LITTLE);\n"
    "      break;\n"
    "    case 'q': to.whole(keep(value)); break;\n"
    "    case 'l': {\n"
    "      const rest = [...spec];\n"
    "      if (!isIterable(value) || value instanceof Map) wrong('a list', value);\n"
    "      if (!Array.isArray(value)) value = Array.from(value);\n"
    "      to.size(value.length);\n"
    "      const isLong = rest[1] === '\\b';\n"
    "      if (rest[0] === 'f' && isLong && value.every((item) => typeof item === 'number')) {\n"
    "        to.bytes(new Uint8Array(Float64Array.from(value).buffer));\n"
    "      } else if (rest[0] === 'i' && isLong && value.every(Number.isSafeInteger)) {\n"
    "        for (const item of value) to.whole(item);\n"
    "      } else for (const item of value) write(rest.values(), item, to);\n"
    "      break;\n"
    "    }\n"
    "    case 'm': {\n"
    "      const isList = isIterable(value) && !(value instanceof Map);\n"
    "      if (!isObject(value) || isList) wrong('an object', value);\n"
    "      const specs = split(spec, 2), pairs = [...pairsOf(value)];\n"
    "      to.size(pairs.length);\n"
    "      for (const pair of pairs) {\n"
    "        specs.forEach((part, i) => write(part.values(), pair[i], to));\n"
    "      }\n"
    "      break;\n"
    "    }\n"
    "    default: {\n"
    "      const count = spec.next().value.charCodeAt(0);\n"
    "      if (!isIterable(value) || value instanceof Map) wrong('a list', value);\n"
    "      const items = unpack(value, count);\n"
    "      split(spec, count).forEach((part, i) => write(part.values(), items[i], to));\n"
    "    }\n"
    "  }\n"
    "}\n"
    "\n"
    "// Takes the letters of a single type.\n"
    "function one(spec) {\n"
    "  const kind = spec.next().value;\n"
    "  if ('iuf'.includes(kind)) return [kind, spec.next().value];\n"
    "  if (kind === 'l') return [kind, ...one(spec)];\n"
    "  if (kind === 'm') return [kind, ...one(spec), ...one(spec)];\n"
    "  if (kind !== 't') return [kind];\n"
    "  const count = spec.next().value;\n"
    "  return [kind, count, ...split(spec, count.charCodeAt(0)).flat()];\n"
    "}\n"
    "const split = (spec, count) => Array.from({ length: count }, () => one(spec));\n"
    "\n"
    "function unpack(value, count) {\n"
    "  const items = Array.from(iterate(value));\n"
    "  if (items.length !== count) {\n"
    "    throw new RangeError(`expected ${count} values, found ${items.length}`);\n"
    "  }\n"
    "  return items;\n"
    "}\n"
    "\n"
    "const isModule = util.types.isModuleNamespaceObject;\n"
    "\n"
    "// What has a member: a module has those of what it exports by default too.\n"
    "function ownerOf(value, name) {\n"
    "  const isIn = !isModule(value) || name in value || value.default == null;\n"
    "  return isIn ? value : value.default;\n"
    "}\n"
    "\n"
    "const PLAIN = new Set([String, Number, Boolean, Symbol, BigInt, Object]);\n"
    "\n"
    "// Whether a function is one that JavaScript calls with `new`.\n"
    "function isClass(value) {\n"
    "  if (PLAIN.has(value) || !value.prototype) return false;\n"
    "  try { Reflect.construct(Object, [], value); } catch { return false; }\n"
    "  return /^\\p{Lu}/u.test(value.name) || "
    "Object.getOwnPropertyNames(value.prototype).length > 1\n"
    "    || /^class\\b/.test(Function.prototype.toString.call(value));\n"
    "}\n"
    "\n"
    "function call(value, self, names, args, name) {\n"
    "  if (isModule(value)) {\n"
    "    value = value.default;\n"
    "    if (!isFunction(value) && isFunction(value?.default)) value = value.default;\n"
    "  }\n"
    "  if (!isFunction(value)) throw new TypeError(`${name} is not a function`);\n"
    "  if (names.length > 0) {\n"
    "    const values = args.splice(args.length - names.length);\n"
    "    args.push(Object.fromEntries(names.map((name, i) => [name, values[i]])));\n"
    "  }\n"
    "  return isClass(value) ? Reflect.construct(value, args) : Reflect.apply(value, self, args);\n"
    "}\n"
    "\n"
    "const isList = (value) => typeof value === 'string' || Array.isArray(value)\n"
    "  || ArrayBuffer.isView(value) && !(value instanceof DataView);\n"
    "\n"
    "// An index before the start counts from the end, as it does for the lists of the program.\n"
    "const placeIn = (value, index) =>\n"
    "  (isList(value) && Number.isInteger(index) && index < 0 ? value.length + index : index);\n"
    "\n"
    "function has(value, item) {\n"
    "  if (isList(value)) return value.includes(item);\n"
    "  if (isFunction(value?.has)) return value.has(item);\n"
    "  return item in value;\n"
    "}\n"
    "\n"
    "function part(value, start, end, step) {\n"
    "  if (!isList(value)) wrong('a list or a text', value);\n"
    "  step = step ?? 1;\n"
    "  if (step === 1) return value.slice(start ?? 0, end ?? undefined);\n"
    "  if (!Number.isInteger(step) || step === 0) {\n"
    "    throw new RangeError(`the step cannot be ${step}`);\n"
    "  }\n"
    "  const [low, high] = step > 0 ? [0, value.length] : [-1, value.length - 1];\n"
    "  const place = (index, other) => (index == null ? other\n"
    "    : Math.min(Math.max(index < 0 ? index + value.length : index, low), high));\n"
    "  const items = [], stop = place(end, step > 0 ? high : low);\n"
    "  const first = place(start, step > 0 ? low : high);\n"
    "  for (let i = first; step > 0 ? i < stop : i > stop; i += step) items.push(value[i]);\n"
    "  return typeof value === 'string' ? items.join('') : items;\n"
    "}\n"
    "\n"
    "function length(value) {\n"
    "  if (typeof value?.length === 'number') return value.length;\n"
    "  if (typeof value?.size === 'number') return value.size;\n"
    "  if (!isObject(value)) wrong('something with a length', value);\n"
    "  return Object.keys(value).length;\n"
    "}\n"
    "\n"
    "function iterate(value) {\n"
    "  if (value != null && isFunction(value[Symbol.iterator])) return value[Symbol.iterator]();\n"
    "  if (value != null && isFunction(value.next)) return value;\n"
    "  if (!isObject(value)) wrong('something to go through', value);\n"
    "  if (util.types.isPromise(value)) wrong('something to go through', value);\n"
    "  return Object.keys(value).values();\n"
    "}\n"
    "\n"
    "function pairsOf(value) {\n"
    "  if (value instanceof Map) return value.entries();\n"
    "  const hasOwn = isIterable(value) || !isObject(value);\n"
    "  return hasOwn ? iterate(value) : Object.entries(value).values();\n"
    "}\n"
    "\n"
    "// As `console.log` writes it, unless it has a way of its own to become a text.\n"
    "function text(value) {\n"
    "  if (typeof value === 'string') return value;\n"
    "  if (!isObject(value)) return isFunction(value) ? util.inspect(value) : String(value);\n"
    "  const own = value.toString;\n"
    "  const isOwn = isFunction(own) && own !== Object.prototype.toString\n"
    "    && own !== Array.prototype.toString;\n"
    "  return isOwn ? String(value) : util.inspect(value);\n"
    "}\n"
    "\n"
    "function number(value, name) {\n"
    "  if (typeof value === 'bigint' && name === 'int') return value;\n"
    "  const isEmpty = value == null || typeof value === 'string' && value.trim() === '';\n"
    "  const made = isEmpty ? NaN : Number(value);\n"
    "  if (typeof value !== 'number' && Number.isNaN(made) || name === 'int' && "
    "!Number.isFinite(made)) {\n"
    "    const shown = isObject(value) ? nameOf(value) : util.inspect(value);\n"
    "    throw new TypeError(`${shown} is not a number`);\n"
    "  }\n"
    "  return name === 'int' ? Math.trunc(made) : made;\n"
    "}\n"
    "\n"
    "const compare = (left, right) => (left < right ? -1 : left > right ? 1 : 0);\n"
    "const listOf = (value) => Array.from(iterate(value));\n"
    "function most(sign, values) {\n"
    "  const items = values.length === 1 ? listOf(values[0]) : values;\n"
    "  if (items.length === 0) throw new RangeError('there is no value to choose from');\n"
    "  return items.reduce((best, item) => (compare(item, best) === sign ? item : best));\n"
    "}\n"
    "\n"
    "const builtins = {\n"
    "  int: (value) => number(value, 'int'), float: (value) => number(value, 'float'),\n"
    "  dict: (pairs) => new Map(pairs), list: listOf,\n"
    "  abs: (value) => (typeof value !== 'bigint' ? Math.abs(value) : value < 0n ? "
    "-value : value),\n"
    "  chr: (value) => String.fromCodePoint(value),\n"
    "  ord(value) {\n"
    "    if ([...value].length !== 1) wrong('a single character', value);\n"
    "    return value.codePointAt(0);\n"
    "  },\n"
    "  max: (...values) => most(1, values), min: (...values) => most(-1, values),\n"
    "  sum: (values) => listOf(values).reduce((all, item) => all + item, 0),\n"
    "  sorted: (values) => listOf(values).sort(compare),\n"
    "  reversed: (values) => listOf(values).reverse(),\n"
    "  *enumerate(values) { let i = 0; for (const item of iterate(values)) yield [i++, item]; },\n"
    "  *zip(...values) {\n"
    "    const all = values.map(iterate);\n"
    "    for (;;) {\n"
    "      const next = all.map((items) => items.next());\n"
    "      if (next.some((item) => item.done)) return;\n"
    "      yield next.map((item) => item.value);\n"
    "    }\n"
    "  },\n"
    "  round(value, digits = 0) {\n"
    "    const [whole, power = 0] = String(value).split('e');\n"
    "    const moved = Number(`${whole}e${Number(power) + digits}`), low = Math.floor(moved);\n"
    "    const rounded = moved - low === 0.5 ? low + Math.abs(low % 2) : Math.round(moved);\n"
    "    const [back, other = 0] = String(rounded).split('e');\n"
    "    return Number(`${back}e${Number(other) - digits}`);\n"
    "  },\n"
    "};\n"
    "\n"
    "function next(value) {\n"
    "  const found = value.next();\n"
    "  return found.done ? END : found.value;\n"
    "}\n"
    "\n"
    "// The file of the program with the name of a module, or null.\n"
    "function fileOf(name) {\n"
    "  if (path.isAbsolute(name) || /^[.@]|:/.test(name)) return null;\n"
    "  for (const start of [name, `${name}/index`]) {\n"
    "    for (const end of ['js', 'mjs', 'cjs', 'ts', 'mts', 'cts']) {\n"
    "      const file = path.resolve(`${start}.${end}`);\n"
    "      if (fs.statSync(file, { throwIfNoEntry: false })?.isFile()) return file;\n"
    "    }\n"
    "  }\n"
    "  return null;\n"
    "}\n"
    "\n"
    "const MISSING = new Set(\n"
    "  ['ERR_MODULE_NOT_FOUND', 'MODULE_NOT_FOUND', 'ERR_UNSUPPORTED_DIR_IMPORT']);\n"
    "\n"
    "async function load(name) {\n"
    "  // Names of packages often have a `-`, which an import of the program cannot write.\n"
    "  const names = [...new Set([name, name.replaceAll('_', '-')])];\n"
    "  for (const file of names.map(fileOf)) {\n"
    "    if (file && /ts$/.test(file) && !process.features.typescript) {\n"
    "      const shown = path.basename(file);\n"
    "      throw new Error(`${shown} needs Node 22.18 or newer, which reads TypeScript`);\n"
    "    }\n"
    "    if (file) return import(pathToFileURL(file));\n"
    "  }\n"
    "  const resolver = createRequire(path.resolve('isimud.js'));\n"
    "  for (const one of names) {\n"
    "    try { return await import(one); } catch (error) {\n"
    "      if (!MISSING.has(error.code)) throw error;\n"
    "    }\n"
    "    let file = null;\n"
    "    try { file = resolver.resolve(one); } catch (error) {\n"
    "      if (!MISSING.has(error.code)) throw error;\n"
    "    }\n"
    "    if (file) return import(pathToFileURL(file));\n"
    "  }\n"
    "  if (name in globalThis) return globalThis[name];\n"
    "  throw new Error(`no module '${name}' was found; \\`isimud add\\` or \\`npm install\\` "
    "adds packages`);\n"
    "}\n"
    "\n"
    "const run = (code) => vm.runInThisContext(code, {\n"
    "  filename: '<isimud>',\n"
    "  importModuleDynamically: vm.constants?.USE_MAIN_CONTEXT_DEFAULT_LOADER,\n"
    "});\n"
    "const isBig = (value) => typeof value === 'bigint';\n"
    "// `===`, except that nothing is like nothing, and that numbers of both kinds can "
    "be the same.\n"
    "function same(left, right) {\n"
    "  const isNumeric = isNumber(left) && isNumber(right);\n"
    "  return left == null || right == null || isNumeric ? left == right : left === right;\n"
    "}\n"
    "\n"
    "const operations = {\n"
    "  '+': (a, b) => a + b, '-': (a, b) => a - b, '*': (a, b) => a * b, '/': (a, b) => a / b,\n"
    "  '//'(a, b) {\n"
    "    if (!isBig(a)) return Math.floor(a / b);\n"
    "    return a / b - BigInt(a % b !== 0n && a < 0n !== b < 0n);\n"
    "  },\n"
    "  '%': (a, b) => a % b, '**': (a, b) => a ** b, '&': (a, b) => a & b, '|': (a, b) => a | b,\n"
    "  '^': (a, b) => a ^ b, '<<': (a, b) => a << b, '>>': (a, b) => a >> b,\n"
    "};\n"
    "const actions = {\n"
    "  load, call: (value, names, ...args) => call(value, undefined, names, args, 'the value'),\n"
    "  export(value, name, module) {\n"
    "    const owner = ownerOf(value, name);\n"
    "    if (owner == null || !(name in Object(owner))) {\n"
    "      throw new SyntaxError(`the module '${module}' has nothing with the name '${name}'`);\n"
    "    }\n"
    "    return owner[name];\n"
    "  },\n"
    "  get: (value, name) => ownerOf(value, name)[name],\n"
    "  set: (value, name, item) => { ownerOf(value, name)[name] = item; },\n"
    "  method(value, name, names, ...args) {\n"
    "    const owner = ownerOf(value, name);\n"
    "    return call(owner[name], owner, names, args, name);\n"
    "  },\n"
    "  item: (value, index) =>\n"
    "    (value instanceof Map ? value.get(index) : value[placeIn(value, index)]),\n"
    "  set_item(value, index, item) {\n"
    "    if (value instanceof Map) value.set(index, item);\n"
    "    else value[placeIn(value, index)] = item;\n"
    "  },\n"
    "  has, part, text, length, iterate, next, unpack, value: (value) => value, truth: Boolean,\n"
    "  pairs: pairsOf, await: (value) => value,\n"
    "  items: (value) => (isFunction(value?.items) ? value.items() : pairsOf(value)),\n"
    "  builtin: (name, ...values) => builtins[name](...values),\n"
    "  evaluate: (code) => run(`(${code.trim().replace(/;$/, '')}\\n)`),\n"
    "  run(code) { run(code); },\n"
    "  version: () => process.versions.node, traceback: () => trace,\n"
    "  neg: (value) => -value, '~': (value) => ~value,\n"
    "  '==': same, '!=': (a, b) => !same(a, b), '<': (a, b) => a < b, '<=': (a, b) => a <= b,\n"
    "  '>': (a, b) => a > b, '>=': (a, b) => a >= b, ...operations,\n"
    "};\n"
    "for (const [name, operation] of Object.entries(operations)) actions[`${name}=`] = operation;\n"
    "\n"
    "function described(error) {\n"
    "  const isError = error instanceof Error || util.types.isNativeError(error);\n"
    "  if (!isError) return `Error: ${text(error)}`;\n"
    "  const words = error.message ? `${error.name}: ${error.message}` : error.name;\n"
    "  return error.cause?.message ? `${words}: ${error.cause.message}` : words;\n"
    "}\n"
    "\n"
    "async function main() {\n"
    "  new Message().tag('A').send();\n"
    "  for (let data = receive(); data !== null; data = receive()) {\n"
    "    let result = new Message();\n"
    "    try {\n"
    "      const from = readerOf(data);\n"
    "      for (let left = from.whole(); left > 0; left--) objects.delete(from.whole());\n"
    "      const action = from.value(), values = from.value();\n"
    "      if (action === 'read') write([...values[1]].values(), values[0], result.tag('R'));\n"
    "      else {\n"
    "        let value = actions[action](...values);\n"
    "        if (action === 'await' || action === 'load') value = await value;\n"
    "        if (value === END) result.tag('Z');\n"
    "        else answer(value, result);\n"
    "      }\n"
    "    } catch (error) {\n"
    "      trace = String(error?.stack ?? error);\n"
    "      result = new Message().tag('E');\n"
    "      result.bytes(Buffer.from(described(error)));\n"
    "    }\n"
    "    result.send();\n"
    "    // What waits only for a value goes on.\n"
    "    await null;\n"
    "  }\n"
    "}\n"
    "main();\n";

/* What the compiler tells about how a type is seen from outside, in `IsimudElement`. */
struct IsimudOutside {
    /* A letter, as in the messages: `i`, `u` and `f` for numbers, `b`, `d` for `decimal`, `s`,
     * `c`, `l` for lists, `m` for maps, `t` for tuples, `r` for what is kept with its type, `o`
     * for the fields of a `python.Object`, `q` for
     * those of a `javascript.Object`, or 0 for the rest. */
    int64_t kind;
    /* What it is made of: the elements of a list, the keys and values of a map, the parts of a
     * tuple, or the fields of an object that is always a value of another language. */
    int64_t count;
    const IsimudElement *const *parts;
    /* Where each part of a tuple starts. */
    const int64_t *starts;
    /* The entries of a map. */
    const IsimudElement *entry;
};

/* A value of another language that the program has. Small ones that never change are kept here, so
 * that reading them needs no message. */
typedef struct {
    /* 0 if nothing uses this place, or the tag of its message. */
    char tag;
    /* Modules stay, as each use of their name asks for them. */
    _Bool is_module;
    int64_t length;
    union {
        int64_t whole;
        double real;
        uint64_t object;
        char *bytes;
        int64_t next_free;
    } as;
} GuestValue;

/* A language in a process of its own. */
typedef struct {
    const char *name;
    /* The versions that work, for errors. */
    const char *versions;
    /* The variable with the path of the program to start. */
    const char *variable;
    /* The program in the language that answers, and the option that comes before it. */
    const char *bridge;
    const char *option;
    /* How the compiler calls the type of its values, in `IsimudOutside`. */
    char kind;
#ifdef ISIMUD_RT_THREADS
    /* The language does one thing at a time, for whichever thread asks. */
    Mutex mutex;
#endif
    GuestValue *values;
    /* The first place stands for no value. */
    int64_t count, room, free;
    Bytes names;
    /* Objects that nothing uses anymore. The language hears of them with the next message. */
    uint64_t *unused;
    size_t unused_count, unused_room;
    ProcessId process;
    _Bool has_started, is_running;
#ifdef _WIN32
    HANDLE input, output;
#else
    int socket;
#endif
} Guest;

static Guest python = {
    .name = "Python",
    .versions = "Python 3.8 or newer",
    .variable = "ISIMUD_PYTHON",
    .bridge = PYTHON_BRIDGE,
    .option = "-c",
    .kind = 'o',
#ifdef ISIMUD_RT_THREADS
    .mutex = NEW_MUTEX,
#endif
    .count = 1,
};

static Guest javascript = {
    .name = "JavaScript",
    .versions = "Node 20 or newer",
    .variable = "ISIMUD_NODE",
    .bridge = JAVASCRIPT_BRIDGE,
    .option = "-e",
    .kind = 'q',
#ifdef ISIMUD_RT_THREADS
    .mutex = NEW_MUTEX,
#endif
    .count = 1,
};

/* An error that has the name of a language between two texts. */
static IsimudString *text_about(const char *before, const Guest *guest, const char *after) {
    IsimudString *text = isimud_rt_string_append(text_of(before), text_of(guest->name));
    return isimud_rt_string_append(text, text_of(after));
}

static _Bool guest_write(const Guest *guest, const char *bytes, size_t count) {
    while (count > 0) {
        size_t most = count < 1 << 30 ? count : (size_t)1 << 30;
#ifdef _WIN32
        DWORD done = 0;
        if (!WriteFile(guest->input, bytes, (DWORD)most, &done, NULL)) {
            return 0;
        }
#else
        ssize_t done = send(guest->socket, bytes, most, MSG_NOSIGNAL);
        if (done < 0) {
            if (errno == EINTR) {
                continue;
            }
            return 0;
        }
#endif
        bytes += done;
        count -= (size_t)done;
    }
    return 1;
}

/* Receives what is there, up to so many bytes. 0 if the language has ended. */
static size_t guest_read(const Guest *guest, char *bytes, size_t most) {
    most = most < 1 << 30 ? most : (size_t)1 << 30;
#ifdef _WIN32
    DWORD done = 0;
    return ReadFile(guest->output, bytes, (DWORD)most, &done, NULL) ? (size_t)done : 0;
#else
    ssize_t done;
    do {
        done = recv(guest->socket, bytes, most, 0);
    } while (done < 0 && errno == EINTR);
    return done > 0 ? (size_t)done : 0;
#endif
}

/* Waits for a message, for `free`. NULL if the language has ended. */
static char *guest_receive(const Guest *guest, size_t *length) {
    /* The language sends nothing after a message, so that this may ask for more than there is. */
    char start[256];
    uint64_t size = 0;
    size_t got = 0, done = 0;
    while (got < sizeof size) {
        done = guest_read(guest, start + got, sizeof start - got);
        if (done == 0) {
            return NULL;
        }
        got += done;
    }
    memcpy(&size, start, sizeof size);
    got -= sizeof size;
    if (size < got || size == 0 || size > PTRDIFF_MAX) {
        return NULL;
    }
    char *bytes = needs(malloc((size_t)size));
    memcpy(bytes, start + sizeof size, got);
    for (; got < size; got += done) {
        done = guest_read(guest, bytes + got, (size_t)size - got);
        if (done == 0) {
            free(bytes);
            return NULL;
        }
    }
    *length = (size_t)size;
    return bytes;
}

/* Lets a language end, and waits until it wrote all it had to. */
static void guest_end(Guest *guest) {
    if (!guest->is_running) {
        return;
    }
    guest->is_running = 0;
#ifdef _WIN32
    CloseHandle(guest->input);
    CloseHandle(guest->output);
    WaitForSingleObject(guest->process, INFINITE);
    CloseHandle(guest->process);
#else
    close(guest->socket);
    while (waitpid(guest->process, NULL, 0) < 0 && errno == EINTR) {
    }
#endif
}

static void end_guests(void) {
    guest_end(&python);
    guest_end(&javascript);
}

/* Starts a program with the bridge of a language. Returns whether it answers. */
static _Bool guest_start_as(Guest *guest, const PathCharacter *name) {
#ifdef _WIN32
    HANDLE theirs[2] = {NULL, NULL};
    if (!CreatePipe(&theirs[0], &guest->input, NULL, 0)) {
        return 0;
    }
    if (!CreatePipe(&guest->output, &theirs[1], NULL, 0)) {
        CloseHandle(theirs[0]);
        CloseHandle(guest->input);
        return 0;
    }
    wchar_t numbers[2][24];
    size_t size = strlen(guest->bridge) + 1;
    wchar_t *script = needs(malloc(size * sizeof *script));
    for (size_t i = 0; i < size; i++) {
        script[i] = (wchar_t)guest->bridge[i];
    }
    for (int i = 0; i < 2; i++) {
        SetHandleInformation(theirs[i], HANDLE_FLAG_INHERIT, HANDLE_FLAG_INHERIT);
        swprintf(numbers[i], 24, L"%llu", (unsigned long long)(uintptr_t)theirs[i]);
    }
    wchar_t option[] = {(wchar_t)guest->option[0], (wchar_t)guest->option[1], 0};
    wchar_t *words[] = {(wchar_t *)name, option, script, numbers[0], numbers[1]};
    const char *reason = spawn(words, 5, 0, NULL, NULL, theirs, &guest->process);
    free(script);
    CloseHandle(theirs[0]);
    CloseHandle(theirs[1]);
#else
    int pair[2];
    if (socketpair(AF_UNIX, SOCK_STREAM, 0, pair) != 0) {
        return 0;
    }
    /* Far from the number that it has there, so that it can become that one. */
    int theirs = fcntl(pair[1], F_DUPFD_CLOEXEC, 16);
    close(pair[1]);
    guest->socket = pair[0];
    (void)fcntl(guest->socket, F_SETFD, FD_CLOEXEC);
#ifdef SO_NOSIGPIPE
    int on = 1;
    (void)setsockopt(guest->socket, SOL_SOCKET, SO_NOSIGPIPE, &on, sizeof on);
#endif
    char number[] = "3";
    char *words[] = {(char *)name, (char *)guest->option, (char *)guest->bridge, number, NULL};
    posix_spawn_file_actions_t actions;
    int reason = theirs < 0 ? errno : posix_spawn_file_actions_init(&actions);
    if (reason == 0) {
        reason = posix_spawn_file_actions_adddup2(&actions, theirs, 3);
        if (reason == 0) {
            LOCK(variables_mutex);
            reason = posix_spawnp(&guest->process, name, &actions, NULL, words, environ);
            UNLOCK(variables_mutex);
        }
        posix_spawn_file_actions_destroy(&actions);
    }
    if (theirs >= 0) {
        close(theirs);
    }
#endif
    if (reason != 0) {
#ifdef _WIN32
        CloseHandle(guest->input);
        CloseHandle(guest->output);
#else
        close(guest->socket);
#endif
        return 0;
    }
    guest->is_running = 1;
    size_t length = 0;
    char *hello = guest_receive(guest, &length);
    if (hello == NULL) {
        guest_end(guest);
        return 0;
    }
    free(hello);
    return 1;
}

/* Starts the Python of the `.venv` of the project that this folder is in, if it has one. Someone
 * else's, which could be in a folder that all can write to, does not count. */
static _Bool start_project_python(void) {
#ifdef _WIN32
    static const wchar_t UP[] = L"..\\", FILE_NAME[] = L"isimud.toml";
    static const wchar_t PROGRAM[] = L".venv\\Scripts\\python.exe";
#else
    static const char UP[] = "../", FILE_NAME[] = "isimud.toml", PROGRAM[] = ".venv/bin/python";
    static const char FOLDER[] = ".venv";
#endif
    enum { MOST_UP = 64, UP_LENGTH = sizeof UP / sizeof *UP - 1 };
    PathCharacter path[MOST_UP * UP_LENGTH + sizeof PROGRAM / sizeof *PROGRAM];
    for (size_t length = 0; length < MOST_UP * UP_LENGTH; length += UP_LENGTH) {
        memcpy(path + length, FILE_NAME, sizeof FILE_NAME);
#ifdef _WIN32
        if (GetFileAttributesW(path) != INVALID_FILE_ATTRIBUTES) {
            memcpy(path + length, PROGRAM, sizeof PROGRAM);
            wchar_t whole[MAX_PATH];
            DWORD size = GetFullPathNameW(path, MAX_PATH, whole, NULL);
            return size > 0 && size < MAX_PATH &&
                   GetFileAttributesW(whole) != INVALID_FILE_ATTRIBUTES &&
                   guest_start_as(&python, whole);
        }
#else
        if (access(path, F_OK) == 0) {
            memcpy(path + length, FOLDER, sizeof FOLDER);
            struct stat found;
            /* Python warns about an environment in a path with `..`. */
            char *whole = realpath(path, NULL);
            if (whole == NULL || stat(whole, &found) != 0 || found.st_uid != geteuid()) {
                free(whole);
                return 0;
            }
            size_t size = strlen(whole);
            whole = needs(realloc(whole, size + sizeof PROGRAM));
            memcpy(whole + size, PROGRAM + sizeof FOLDER - 1, sizeof PROGRAM - sizeof FOLDER + 1);
            _Bool is_started = guest_start_as(&python, whole);
            free(whole);
            return is_started;
        }
#endif
        memcpy(path + length, UP, sizeof UP);
    }
    return 0;
}

/* Finds the program of a language: the one in its variable, that of the project or of the active
 * environment for Python, or the one that a command would start. Returns an error if there is none. */
static IsimudString *guest_start(Guest *guest) {
    if (guest->is_running) {
        return NULL;
    }
    if (guest->has_started) {
        return text_about("", guest, " has ended, so its values are gone");
    }
    /* What this program wrote comes before what the language writes. */
    fflush(stdout);
    _Bool is_python = guest == &python;
#ifdef _WIN32
    const wchar_t *chosen = _wgetenv(is_python ? L"ISIMUD_PYTHON" : L"ISIMUD_NODE");
    const wchar_t *home = is_python ? _wgetenv(L"VIRTUAL_ENV") : NULL;
    static const wchar_t *const PYTHONS[] = {L"python", L"py", L"python3", NULL};
    static const wchar_t *const NODES[] = {L"node", NULL};
    static const wchar_t INSIDE[] = L"\\Scripts\\python.exe";
#else
    const char *chosen = getenv(guest->variable);
    const char *home = is_python ? getenv("VIRTUAL_ENV") : NULL;
    static const char *const PYTHONS[] = {"python3", "python", NULL};
    static const char *const NODES[] = {"node", "nodejs", NULL};
    static const char INSIDE[] = "/bin/python";
#endif
    char error[128];
    if (chosen != NULL && *chosen != 0) {
        guest->has_started = guest_start_as(guest, chosen);
        snprintf(error, sizeof error, "the program in `%s` does not work as %s", guest->variable,
                 guest->versions);
    } else {
        guest->has_started = is_python && start_project_python();
        if (!guest->has_started && home != NULL && *home != 0) {
            size_t length = 0;
            while (home[length] != 0) {
                length++;
            }
            PathCharacter *path = needs(malloc(length * sizeof *path + sizeof INSIDE));
            memcpy(path, home, length * sizeof *path);
            memcpy(path + length, INSIDE, sizeof INSIDE);
            guest->has_started = guest_start_as(guest, path);
            free(path);
        }
        const PathCharacter *const *names = is_python ? PYTHONS : NODES;
        for (; *names != NULL && !guest->has_started; names++) {
            guest->has_started = guest_start_as(guest, *names);
        }
        snprintf(error, sizeof error, "no %s was found; install it, or put its path in `%s`",
                 guest->versions, guest->variable);
    }
    if (!guest->has_started) {
        return text_of(error);
    }
    at_finish = end_guests;
    return NULL;
}

static void put_size(Bytes *to, uint64_t size) {
    keep_bytes(to, (const char *)&size, sizeof size);
}

static void put_text(Bytes *to, char tag, const char *bytes, int64_t length) {
    keep_bytes(to, &tag, 1);
    put_size(to, (uint64_t)length);
    keep_bytes(to, bytes, (size_t)length);
}

static void put_kept(const Guest *guest, Bytes *to, int64_t id) {
    const GuestValue *value = &guest->values[id];
    switch (value->tag) {
    case 'S':
        put_text(to, 'S', value->as.bytes, value->length);
        break;
    case 'I': case 'D': case 'O':
        keep_bytes(to, &value->tag, 1);
        keep_bytes(to, (const char *)&value->as, 8);
        break;
    default:
        keep_bytes(to, &value->tag, 1);
    }
}

enum { DEEPEST_FOR_GUESTS = 500 };

/* The letter that the `array` of Python has for a number, or 0. */
static char letter_of(char kind, int64_t size) {
    if (kind == 'b') {
        return '?';
    }
    if (kind == 'f') {
        return size == 4 ? 'f' : 'd';
    }
    char letter = size == 1 ? 'b' : size == 2 ? 'h' : size == 4 ? 'i' : size == 8 ? 'q' : 0;
    return kind == 'u' && letter != 0 ? (char)(letter - 'a' + 'A') : letter;
}

/* Adds the value in a slot to a message. Returns why it cannot, which comes after the name of the
 * language, or NULL. */
static const char *put_value(const Guest *guest, Bytes *to, const IsimudElement *element,
                             const char *slot, int depth) {
    static const char NO_TYPE[] = " takes numbers, texts, lists, maps and tuples of them, and its "
                                  "own values";
    const IsimudOutside *outside = element->outside;
    if (outside == NULL || outside->kind == 0) {
        return NO_TYPE;
    }
    if (depth > DEEPEST_FOR_GUESTS) {
        return " cannot take a value with so many others inside each other";
    }
    const char *reason = NULL;
    char kind = (char)outside->kind;
    switch (kind) {
    case 'b':
        keep_bytes(to, *slot ? "T" : "F", 1);
        break;
    case 'f': {
        double value = float_at(element, slot);
        keep_bytes(to, "D", 1);
        keep_bytes(to, (const char *)&value, sizeof value);
        break;
    }
    case 'i': case 'u': {
        if (element->size == 16 || (kind == 'u' && element->size == 8)) {
            Wide value = 0;
            memcpy(&value, slot, (size_t)element->size);
            keep_bytes(to, kind == 'i' ? "J" : "K", 1);
            keep_bytes(to, (const char *)&value, sizeof value);
            break;
        }
        int64_t value = 0;
        switch (element->size) {
        case 1: value = kind == 'i' ? *(const int8_t *)slot : *(const uint8_t *)slot; break;
        case 2: value = kind == 'i' ? *(const int16_t *)slot : *(const uint16_t *)slot; break;
        case 4:
            value = kind == 'i' ? *(const int32_t *)slot : (int64_t)*(const uint32_t *)slot;
            break;
        default: value = *(const int64_t *)slot;
        }
        keep_bytes(to, "I", 1);
        keep_bytes(to, (const char *)&value, sizeof value);
        break;
    }
    case 'd': {
        if (guest != &python) {
            return NO_TYPE;
        }
        const IsimudDecimal *value = (const IsimudDecimal *)slot;
        IsimudString *text = isimud_rt_string_from_decimal(value->low, value->high, value->scale);
        put_text(to, 'X', text->bytes, text->length);
        isimud_rt_string_release(text);
        break;
    }
    case 's': {
        const IsimudString *text = *(IsimudString *const *)slot;
        put_text(to, 'S', text->bytes, text->length);
        break;
    }
    case 'c': {
        char bytes[4];
        put_text(to, 'S', bytes, encode(*(const uint32_t *)slot, bytes));
        break;
    }
    case 'o': case 'q':
        if (kind != guest->kind) {
            return NO_TYPE;
        }
        put_kept(guest, to, *(const int64_t *)slot);
        break;
    case 'r': {
        const IsimudList *value = *(IsimudList *const *)slot;
        if (value == NULL) {
            keep_bytes(to, "N", 1);
            break;
        }
        return put_value(guest, to, value->element, element_at(value, 0), depth + 1);
    }
    case 't':
        keep_bytes(to, "U", 1);
        put_size(to, (uint64_t)outside->count);
        for (int64_t i = 0; i < outside->count && reason == NULL; i++) {
            reason = put_value(guest, to, outside->parts[i], slot + outside->starts[i], depth + 1);
        }
        break;
    case 'l': {
        const IsimudList *list = *(IsimudList *const *)slot;
        const IsimudElement *inner = outside->parts[0];
        const IsimudOutside *type = inner->outside;
        if (type == NULL || type->kind == 0) {
            return NO_TYPE;
        }
        char letter = strchr("iufb", (int)type->kind) == NULL
            ? 0 : letter_of((char)type->kind, inner->size);
        if (letter != 0 && list->length > 0) {
            keep_bytes(to, "A", 1);
            keep_bytes(to, &letter, 1);
            put_size(to, (uint64_t)list->length);
            keep_bytes(to, element_at(list, 0), (size_t)(list->length * inner->size));
            break;
        }
        keep_bytes(to, "L", 1);
        put_size(to, (uint64_t)list->length);
        for (int64_t i = 0; i < list->length && reason == NULL; i++) {
            reason = put_value(guest, to, inner, element_at(list, i), depth + 1);
        }
        break;
    }
    default: {
        const IsimudList *map = *(IsimudList *const *)slot;
        int64_t start = outside->entry->value_offset;
        keep_bytes(to, "M", 1);
        put_size(to, (uint64_t)map->length);
        for (int64_t i = 0; i < map->length && reason == NULL; i++) {
            const char *entry = element_at(map, i);
            reason = put_value(guest, to, outside->parts[0], entry, depth + 1);
            if (reason == NULL) {
                reason = put_value(guest, to, outside->parts[1], entry + start, depth + 1);
            }
        }
    }
    }
    return reason;
}

/* Sends a message after its first part, which tells the values that are not used anymore, and
 * waits for the answer. The length comes first, for which `message` has left room. */
static char *guest_exchange(Guest *guest, Bytes *message, size_t *length) {
    uint64_t size = message->length - sizeof size;
    memcpy(message->bytes, &size, sizeof size);
    /* What this program wrote comes before what the language writes. */
    fflush(stdout);
    _Bool is_sent = guest_write(guest, message->bytes, message->length);
    char *answer = is_sent ? guest_receive(guest, length) : NULL;
    if (answer == NULL) {
        guest_end(guest);
        failure = text_about("", guest, " ended before it answered");
        return NULL;
    }
    if (answer[0] == 'E') {
        failure = new_string(answer + 1, (int64_t)*length - 1, (int64_t)*length - 1);
        free(answer);
        return NULL;
    }
    return answer;
}

static Bytes guest_message(Guest *guest) {
    Bytes message = {NULL, 0, 0};
    put_size(&message, 0);
    put_size(&message, guest->unused_count);
    keep_bytes(&message, (const char *)guest->unused, guest->unused_count * sizeof *guest->unused);
    guest->unused_count = 0;
    return message;
}

static void guest_unuse(Guest *guest, uint64_t object) {
    if (guest->unused_count == guest->unused_room) {
        guest->unused_room = guest->unused_room == 0 ? 64 : guest->unused_room * 2;
        guest->unused = needs(realloc(guest->unused, guest->unused_room * sizeof *guest->unused));
    }
    guest->unused[guest->unused_count++] = object;
}

/* Finds a place for a value. */
static int64_t guest_keep(Guest *guest, GuestValue value) {
    int64_t id = guest->free;
    if (id != 0) {
        guest->free = guest->values[id].as.next_free;
    } else {
        if (guest->count >= guest->room) {
            guest->room = guest->room == 0 ? 64 : guest->room * 2;
            guest->values = needs(realloc(guest->values,
                                          (size_t)guest->room * sizeof *guest->values));
        }
        id = guest->count++;
    }
    guest->values[id] = value;
    return id;
}

/* Asks a language for something, and gives the place of its answer. 0 if `next` found no more. */
static int64_t guest_ask(Guest *guest, IsimudString *action, IsimudList *values) {
    int64_t id = 0;
    LOCK(guest->mutex);
    failure = guest_start(guest);
    if (failure == NULL) {
        Bytes message = guest_message(guest);
        put_text(&message, 'S', action->bytes, action->length);
        keep_bytes(&message, "L", 1);
        put_size(&message, (uint64_t)values->length);
        const char *reason = NULL;
        for (int64_t i = 0; i < values->length && reason == NULL; i++) {
            reason = put_value(guest, &message, values->element, element_at(values, i), 0);
        }
        size_t length = 0;
        char *answer = NULL;
        if (reason != NULL) {
            failure = text_about("", guest, reason);
        } else {
            answer = guest_exchange(guest, &message, &length);
        }
        free(message.bytes);
        if (answer != NULL && answer[0] != 'Z') {
            GuestValue value = {.tag = answer[0]};
            if (value.tag == 'S') {
                value.length = (int64_t)length - 1;
                value.as.bytes = needs(malloc(length));
                memcpy(value.as.bytes, answer + 1, length - 1);
            } else if (length > 8) {
                memcpy(&value.as, answer + 1, 8);
            }
            id = guest_keep(guest, value);
        }
        free(answer);
    }
    UNLOCK(guest->mutex);
    isimud_rt_string_release(action);
    isimud_rt_list_release(values);
    return id;
}

/* The letter that tells what a value is, as in the messages. */
static int64_t guest_letter(Guest *guest, int64_t id) {
    LOCK(guest->mutex);
    char letter = guest->values[id].tag;
    UNLOCK(guest->mutex);
    return letter;
}

/* The place of a module that was imported before, or 0. */
static int64_t guest_known(Guest *guest, IsimudString *name) {
    int64_t found = 0;
    LOCK(guest->mutex);
    /* Each one is its place, the length of its name, and the name. */
    for (size_t at = 0; at < guest->names.length && found == 0;) {
        int64_t parts[2];
        memcpy(parts, guest->names.bytes + at, sizeof parts);
        at += sizeof parts;
        if (parts[1] == name->length &&
            memcmp(guest->names.bytes + at, name->bytes, (size_t)parts[1]) == 0) {
            found = parts[0];
        }
        at += (size_t)parts[1];
    }
    UNLOCK(guest->mutex);
    isimud_rt_string_release(name);
    return found;
}

/* Notes the place of a module, which stays from now on. */
static void guest_note(Guest *guest, IsimudString *name, int64_t id) {
    int64_t parts[2] = {id, name->length};
    LOCK(guest->mutex);
    guest->values[id].is_module = 1;
    keep_bytes(&guest->names, (const char *)parts, sizeof parts);
    keep_bytes(&guest->names, name->bytes, (size_t)name->length);
    UNLOCK(guest->mutex);
    isimud_rt_string_release(name);
}

/* Called once nothing in the program has a value. */
static void guest_forget(Guest *guest, int64_t id) {
    if (id == 0) {
        return;
    }
    LOCK(guest->mutex);
    GuestValue *value = &guest->values[id];
    if (!value->is_module) {
        if (value->tag == 'S') {
            free(value->as.bytes);
        } else if (value->tag == 'O' && guest->is_running) {
            guest_unuse(guest, value->as.object);
        }
        *value = (GuestValue){.tag = 0, .as.next_free = guest->free};
        guest->free = id;
    }
    UNLOCK(guest->mutex);
}

/* Describes a type to a language. Returns 0 if it has no values there. */
static _Bool put_spec(const Guest *guest, Bytes *to, const IsimudElement *element) {
    const IsimudOutside *outside = element->outside;
    char kind = outside == NULL ? 0 : (char)outside->kind;
    if (kind == 0 || (kind == 'r' && outside->count == 0) || (kind == 'd' && guest != &python)) {
        return 0;
    }
    char spec[2] = {kind == 'r' ? guest->kind : kind,
                    (char)(kind == 't' ? outside->count : element->size)};
    keep_bytes(to, spec, strchr("iuft", kind) == NULL ? 1 : 2);
    for (int64_t i = 0; kind != 'r' && i < outside->count; i++) {
        if (!put_spec(guest, to, outside->parts[i])) {
            return 0;
        }
    }
    return 1;
}

typedef struct {
    const char *at;
    /* Whether something has no place in its type. What was made is whole all the same. */
    _Bool is_wrong;
} GuestAnswer;

static uint64_t get_size(GuestAnswer *from) {
    uint64_t size;
    memcpy(&size, from->at, sizeof size);
    from->at += sizeof size;
    return size;
}

/* Fills a slot, which holds nothing yet, with the next value of an answer. */
static void get_value(Guest *guest, GuestAnswer *from, const IsimudElement *element, char *slot) {
    const IsimudOutside *outside = element->outside;
    switch ((char)outside->kind) {
    case 's': {
        int64_t length = (int64_t)get_size(from);
        *(IsimudString **)slot = new_string(from->at, length, length);
        from->at += length;
        break;
    }
    case 'd': {
        int64_t length = (int64_t)get_size(from);
        _Bool is_exact = 0;
        if (!read_decimal(from->at, from->at + length, (IsimudDecimal *)slot, &is_exact) ||
            !is_exact) {
            *(IsimudDecimal *)slot = (IsimudDecimal){0, 0, 0};
            from->is_wrong = 1;
        }
        from->at += length;
        break;
    }
    case 'r': {
        const IsimudElement *fields = outside->parts[0];
        int64_t id = guest_keep(guest, (GuestValue){.tag = 'O', .as.object = get_size(from)});
        IsimudList *object = isimud_rt_list_reserve(&isimud_rt_empty_list, fields, 1);
        memcpy(element_at(object, 0), &id, sizeof id);
        object->length = 1;
        *(IsimudList **)slot = object;
        break;
    }
    case 't':
        for (int64_t i = 0; i < outside->count; i++) {
            get_value(guest, from, outside->parts[i], slot + outside->starts[i]);
        }
        break;
    case 'l': {
        const IsimudElement *inner = outside->parts[0];
        int64_t count = (int64_t)get_size(from);
        IsimudList *list = &isimud_rt_empty_list;
        if (count > 0) {
            list = isimud_rt_list_reserve(list, inner, count);
            memset(element_at(list, 0), 0, (size_t)(count * inner->size));
        }
        if (count > 0 && strchr("iufbc", (int)inner->outside->kind) != NULL) {
            size_t size = (size_t)(count * inner->size);
            memcpy(element_at(list, 0), from->at, size);
            from->at += size;
            list->length = count;
        }
        for (; list->length < count; list->length++) {
            get_value(guest, from, inner, element_at(list, list->length));
        }
        *(IsimudList **)slot = list;
        break;
    }
    case 'm': {
        const IsimudElement *entry = outside->entry;
        const IsimudElement *value = outside->parts[1];
        IsimudList *map = &isimud_rt_empty_list;
        for (uint64_t left = get_size(from); left > 0; left--) {
            int64_t before = map->length;
            char *key = needs(calloc(1, (size_t)entry->size));
            get_value(guest, from, outside->parts[0], key);
            map = isimud_rt_map_add(map, entry, key);
            char *place = element_at(map, isimud_rt_map_position) + entry->value_offset;
            if (map->length == before) {
                /* The language can tell keys apart that are the same here. The first one stays. */
                from->is_wrong = 1;
                memset(key, 0, (size_t)entry->size);
                place = key;
            }
            get_value(guest, from, value, place);
            free(key);
        }
        *(IsimudList **)slot = map;
        break;
    }
    default:
        memcpy(slot, from->at, (size_t)element->size);
        from->at += element->size;
    }
}

/* Gives a value as one of the type that the compiler describes, in an `any`. */
static IsimudList *guest_read_as(Guest *guest, int64_t id, int64_t type) {
    const IsimudElement *element = (const IsimudElement *)(intptr_t)type;
    IsimudList *result = NULL;
    LOCK(guest->mutex);
    const GuestValue *known = &guest->values[id];
    char kind = (char)element->outside->kind;
    int64_t size = element->size;
    if ((known->tag == 'I' && size == 8 && (kind == 'i' || kind == 'f')) ||
        (known->tag == 'D' && size == 8 && kind == 'f') || (known->tag == 'S' && kind == 's') ||
        ((known->tag == 'T' || known->tag == 'F') && kind == 'b')) {
        /* It is here already. */
        result = isimud_rt_list_reserve(&isimud_rt_empty_list, element, 1);
        char *slot = element_at(result, 0);
        if (kind == 's') {
            *(IsimudString **)slot = new_string(known->as.bytes, known->length, known->length);
        } else if (kind == 'b') {
            *slot = known->tag == 'T';
        } else if (kind == 'f') {
            *(double *)slot = known->tag == 'D' ? known->as.real : (double)known->as.whole;
        } else {
            *(int64_t *)slot = known->as.whole;
        }
        result->length = 1;
    } else {
        failure = guest_start(guest);
    }
    if (result == NULL && failure == NULL) {
        Bytes message = guest_message(guest);
        put_text(&message, 'S', "read", 4);
        keep_bytes(&message, "L", 1);
        put_size(&message, 2);
        put_kept(guest, &message, id);
        Bytes spec = {NULL, 0, 0};
        size_t length = 0;
        char *answer = NULL;
        if (put_spec(guest, &spec, element)) {
            put_text(&message, 'S', spec.bytes, (int64_t)spec.length);
            answer = guest_exchange(guest, &message, &length);
        } else {
            failure = text_about("", guest, " has no values of this type");
        }
        free(spec.bytes);
        free(message.bytes);
        if (answer != NULL) {
            GuestAnswer from = {answer + 1, 0};
            result = isimud_rt_list_reserve(&isimud_rt_empty_list, element, 1);
            memset(element_at(result, 0), 0, (size_t)size);
            get_value(guest, &from, element, element_at(result, 0));
            result->length = 1;
            free(answer);
            if (from.is_wrong) {
                failure = text_about("a value of ", guest, " does not fit in its type here");
            }
        }
    }
    UNLOCK(guest->mutex);
    if (failure != NULL && result != NULL) {
        isimud_rt_list_release(result);
        result = NULL;
    }
    return result;
}

/* The text of a value inside another one, which has no way to fail. */
static IsimudString *guest_text(Guest *guest, int64_t id) {
    IsimudList *values = &isimud_rt_empty_list;
    IsimudString *text = NULL;
    const IsimudOutside KEPT = {guest->kind, 0, NULL, NULL, NULL};
    const IsimudElement VALUE = {sizeof(int64_t), NULL, NULL, NULL, KIND_OTHER, NULL, 0, 0,
                                      NULL, 0, NULL, NULL, &KEPT};
    /* Another error may wait to be handled. */
    IsimudString *waiting_failure = failure;
    failure = NULL;
    values = isimud_rt_list_reserve(values, &VALUE, 1);
    memcpy(element_at(values, 0), &id, sizeof id);
    values->length = 1;
    int64_t made = guest_ask(guest, text_of("text"), values);
    if (failure != NULL) {
        isimud_rt_string_release(failure);
        text = text_about("<value of ", guest, " without text>");
    } else {
        LOCK(guest->mutex);
        const GuestValue *value = &guest->values[made];
        text = value->tag == 'S' ? new_string(value->as.bytes, value->length, value->length)
                                 : text_about("<long text of ", guest, ">");
        UNLOCK(guest->mutex);
        guest_forget(guest, made);
    }
    failure = waiting_failure;
    return text;
}

int64_t isimud_rt_python_ask(IsimudString *action, IsimudList *values) {
    return guest_ask(&python, action, values);
}

int64_t isimud_rt_python_letter(int64_t id) { return guest_letter(&python, id); }

int64_t isimud_rt_python_known(IsimudString *name) { return guest_known(&python, name); }

void isimud_rt_python_note(IsimudString *name, int64_t id) { guest_note(&python, name, id); }

void isimud_rt_python_forget(int64_t id) { guest_forget(&python, id); }

IsimudList *isimud_rt_python_read(int64_t id, int64_t type) { return guest_read_as(&python, id, type); }

IsimudString *isimud_rt_python_text(int64_t id) { return guest_text(&python, id); }

int64_t isimud_rt_javascript_ask(IsimudString *action, IsimudList *values) {
    return guest_ask(&javascript, action, values);
}

int64_t isimud_rt_javascript_letter(int64_t id) { return guest_letter(&javascript, id); }

int64_t isimud_rt_javascript_known(IsimudString *name) { return guest_known(&javascript, name); }

void isimud_rt_javascript_note(IsimudString *name, int64_t id) { guest_note(&javascript, name, id); }

void isimud_rt_javascript_forget(int64_t id) { guest_forget(&javascript, id); }

IsimudList *isimud_rt_javascript_read(int64_t id, int64_t type) { return guest_read_as(&javascript, id, type); }

IsimudString *isimud_rt_javascript_text(int64_t id) { return guest_text(&javascript, id); }

/* Runs before the program's `main`. */
void isimud_rt_start(int32_t count, char **values) {
#ifdef _WIN32
    /* Those in `values` went through the code page of the system. */
    (void)count;
    (void)values;
    if (_configure_wide_argv(_crt_argv_unexpanded_arguments) == 0) {
        argument_count = __argc;
        arguments = __wargv;
    }
#else
    argument_count = count;
    arguments = values;
#endif
#ifdef _WIN32
    /* Programs write the same bytes everywhere, so "\n" must stay as it is. */
    _setmode(_fileno(stdout), _O_BINARY);
    _setmode(_fileno(stderr), _O_BINARY);
    use_utf8_console();
    atexit(restore_console);
#endif
    const char *here = __builtin_frame_address(0);
    size_t available = available_stack(here);
    size_t reserve = STACK_RESERVE;
    if (reserve > available / 2) {
        reserve = available / 2;
    }
    isimud_rt_stack_limit = (char *)((uintptr_t)here - (available - reserve));
#ifdef ISIMUD_RT_THREADS
    running = 1;
#endif
}

/* ---- std.vytra: windows, whose page the browser of the system draws ---- */

/* The compiler adds the files of `library/runtime/vytra` at the end. */
#ifdef ISIMUD_RT_HAS_PAGE
extern const char isimud_rt_vytra_style[];
extern const char isimud_rt_vytra_script[];
#else
static const char isimud_rt_vytra_style[] = "";
static const char isimud_rt_vytra_script[] = "";
#endif

/* A text as JSON writes it. */
IsimudString *isimud_rt_vytra_quote(IsimudString *text) {
    int64_t extra = 2;
    for (int64_t i = 0; i < text->length; i++) {
        unsigned char byte = (unsigned char)text->bytes[i];
        extra += byte < ' ' ? 5 : byte == '"' || byte == '\\';
    }
    IsimudString *result = new_string("\"", 1, text->length + extra);
    char *to = result->bytes + 1;
    for (int64_t i = 0; i < text->length; i++) {
        unsigned char byte = (unsigned char)text->bytes[i];
        if (byte < ' ') {
            static const char digits[] = "0123456789abcdef";
            memcpy(to, "\\u00", 4);
            to[4] = digits[byte >> 4];
            to[5] = digits[byte & 15];
            to += 6;
            continue;
        }
        if (byte == '"' || byte == '\\') {
            *to++ = '\\';
        }
        *to++ = (char)byte;
    }
    *to++ = '"';
    result->length = to - result->bytes;
    isimud_rt_string_release(text);
    return result;
}

#if defined(__linux__) || defined(_WIN32) || defined(__APPLE__)
/* The window of the program. Only the first thread uses it. */
static struct {
    _Bool is_open;
    _Bool is_ready;
    _Bool is_shown;
    /* The page has shown the last tree. */
    _Bool is_page_done;
    /* The program knows what the page said since the last tree. */
    _Bool is_heard;
    /* Of the page behind everything, as CSS writes it. */
    char color[64];
    /* Of the last tree. The numbers of actions are those of one tree. */
    int64_t version;
    _Bool is_closed;
    /* Why the window cannot go on, if it cannot. */
    const char *problem;
    /* What the page said last. */
    _Bool has_message;
    int64_t action;
    IsimudString *text;
} vytra;

/* What each system does. `make` starts a window with a page, without showing it, or sets `problem`.
 * `turn` waits until something happens to the window, and handles it. */
static _Bool vytra_is_first_thread(void);
static void vytra_make(const char *title, int width, int height, const char *theme,
                       const char *icon, const char *page);
static void vytra_turn(void);
static void vytra_run_script(const IsimudString *script);
static void vytra_present(void);
static void vytra_end(void);
/* Makes `turn` return. Any thread can call it. */
static void vytra_wake(void);
/* Asks for a file (0), a new file (1) or a folder (2). The caller frees the path, or gets NULL. */
static char *vytra_pick(int what, char *kinds, const char *name);

/* A thread has asked to show the view again. */
static int vytra_is_old;
/* `vytra_wake` has what it needs. */
static int vytra_can_wake;

static const char vytra_bad_icon[] = "the icon cannot be read: it must be a PNG picture";

/* The page sends `ready` with its color once, and `shown` after each tree. An action is the version of the tree, a
 * space, its number, a line break and a text. */
static void vytra_hear(const char *text) {
    if (strncmp(text, "ready ", 6) == 0) {
        (void)snprintf(vytra.color, sizeof vytra.color, "%s", text + 6);
        vytra.is_ready = 1;
        return;
    }
    if (strcmp(text, "shown") == 0) {
        vytra.is_page_done = 1;
        return;
    }
    char *end = NULL;
    if (strtoll(text, &end, 10) != vytra.version) {
        /* The page sends it again, with the number that it has in the new tree. */
        return;
    }
    vytra.action = strtoll(end, &end, 10);
    isimud_rt_string_release(vytra.text);
    vytra.text = text_of(*end == '\n' ? end + 1 : end);
    vytra.has_message = 1;
}

/* Lets the window work until it says something. Fails if it cannot go on. */
static void vytra_run_until(const _Bool *is_done) {
    while (!*is_done && !vytra.is_closed && vytra.problem == NULL) {
        vytra_turn();
    }
    if (vytra.problem != NULL) {
        failure = text_of(vytra.problem);
    }
}

static void *vytra_memory(size_t size) {
    void *memory = calloc(1, size);
    if (memory == NULL) {
        static const char message[] = "out of memory";
        isimud_rt_panic(message, sizeof message - 1);
    }
    return memory;
}

/* Ends a text with a zero byte for C. The caller frees it. */
static char *vytra_text(IsimudString *text) {
    char *copy = vytra_memory((size_t)text->length + 1);
    memcpy(copy, text->bytes, (size_t)text->length);
    isimud_rt_string_release(text);
    return copy;
}

void isimud_rt_vytra_close(void) {
    __atomic_store_n(&vytra_can_wake, 0, __ATOMIC_RELEASE);
    vytra_end();
    isimud_rt_string_release(vytra.text);
    memset(&vytra, 0, sizeof vytra);
}

void isimud_rt_vytra_open(IsimudString *title, int64_t width, int64_t height, IsimudString *theme,
                         IsimudString *icon, _Bool has_glass) {
    const char *reason = NULL;
    if (!vytra_is_first_thread()) {
        reason = "only the first thread of a program can open a window";
    } else if (vytra.is_open) {
        reason = "the program already has a window";
    }
    if (reason != NULL) {
        isimud_rt_string_release(title);
        isimud_rt_string_release(theme);
        isimud_rt_string_release(icon);
        failure = text_of(reason);
        return;
    }
    vytra.is_open = 1;
    char *title_text = vytra_text(title);
    char *theme_text = vytra_text(theme);
    char *icon_text = vytra_text(icon);
    IsimudString *page = text_of("<!doctype html><html data-vytra-theme=\"");
    page = isimud_rt_string_append(page, text_of(theme_text));
    page = isimud_rt_string_append(
        page, text_of(has_glass ? "\" data-isimud-glass=\"" : ""));
    /* Nothing comes from the network, and nothing goes there. */
    page = isimud_rt_string_append(
        page, text_of("\"><meta charset=\"utf-8\"><meta http-equiv=\"Content-Security-Policy\" "
                      "content=\"default-src 'none'; style-src 'unsafe-inline'; "
                      "script-src 'unsafe-inline'\"><style>"));
    page = isimud_rt_string_append(page, text_of(isimud_rt_vytra_style));
    page = isimud_rt_string_append(
        page, text_of("</style><body class=\"vytra-root\"><div id=\"root\"></div><script>"));
    page = isimud_rt_string_append(page, text_of(isimud_rt_vytra_script));
    page = isimud_rt_string_append(page, text_of("</script></body></html>"));
    char *page_text = vytra_text(page);
    vytra_make(title_text, (int)(width < 16384 ? width : 16384),
               (int)(height < 16384 ? height : 16384), theme_text, icon_text,
               page_text);
    free(title_text);
    free(theme_text);
    free(icon_text);
    vytra_run_until(&vytra.is_ready);
    free(page_text);
    if (failure != NULL) {
        isimud_rt_vytra_close();
    } else {
        __atomic_store_n(&vytra_can_wake, 1, __ATOMIC_RELEASE);
    }
}

void isimud_rt_vytra_show(IsimudString *tree) {
    IsimudString *script = isimud_rt_string_append(text_of("isimud.show("), tree);
    char end[64];
    vytra.version++;
    (void)snprintf(end, sizeof end, ",%lld,%d)", (long long)vytra.version, vytra.is_heard);
    script = isimud_rt_string_append(script, text_of(end));
    vytra.is_heard = 0;
    vytra.is_page_done = 0;
    vytra_run_script(script);
    isimud_rt_string_release(script);
    if (!vytra.is_shown) {
        /* Not before, or an empty window would be seen. */
        vytra.is_shown = 1;
        vytra_present();
    }
}

int64_t isimud_rt_vytra_wait(void) {
    /* What the program has written so far is seen while it waits. */
    fflush(stdout);
    while (vytra.problem == NULL) {
        if (vytra.is_closed) {
            return -1;
        }
        if (vytra.has_message) {
            vytra.has_message = 0;
            vytra.is_heard = 1;
            return vytra.action;
        }
        /* Not faster than the page can show it. */
        if (vytra.is_page_done && __atomic_exchange_n(&vytra_is_old, 0, __ATOMIC_ACQ_REL)) {
            return -2;
        }
        vytra_turn();
    }
    failure = text_of(vytra.problem);
    return -1;
}

void isimud_rt_vytra_refresh(void) {
    __atomic_store_n(&vytra_is_old, 1, __ATOMIC_RELEASE);
    if (__atomic_load_n(&vytra_can_wake, __ATOMIC_ACQUIRE)) {
        vytra_wake();
    }
}

/* What a test chooses. */
static IsimudString *vytra_answer = NULL;

void isimud_rt_vytra_answer(IsimudString *path) {
    isimud_rt_string_release(vytra_answer);
    vytra_answer = path;
}

IsimudString *isimud_rt_vytra_pick(int64_t what, IsimudString *kinds, IsimudString *name) {
    IsimudString *result = vytra_answer;
    vytra_answer = NULL;
    if (result == NULL && !vytra_is_first_thread()) {
        failure = text_of("only the first thread of a program can ask for a file");
    } else if (result == NULL && !vytra.is_open) {
        failure = text_of("there is no window to choose a file in");
    }
    if (result != NULL || failure != NULL) {
        isimud_rt_string_release(kinds);
        isimud_rt_string_release(name);
        return result;
    }
    char *kinds_text = vytra_text(kinds);
    char *name_text = vytra_text(name);
    char *path = vytra_pick((int)what, kinds_text, name_text);
    result = text_of(path == NULL ? "" : path);
    free(path);
    free(name_text);
    free(kinds_text);
    return result;
}

IsimudString *isimud_rt_vytra_written(void) {
    IsimudString *text = vytra.text != NULL ? vytra.text : text_of("");
    vytra.text = NULL;
    return text;
}
#endif

#ifdef __linux__
/* Of GTK 4 and WebKitGTK, loaded only by programs that open a window. */
typedef struct {
    float red, green, blue, alpha;
} VytraColor;

#define VYTRA_FUNCTIONS(F)                                                                         \
    F(void, gtk_disable_setlocale, (void))                                                         \
    F(int, gtk_init_check, (void))                                                                 \
    F(void *, gtk_window_new, (void))                                                              \
    F(void, gtk_window_set_title, (void *, const char *))                                          \
    F(void, gtk_window_set_default_size, (void *, int, int))                                       \
    F(void, gtk_window_set_child, (void *, void *))                                                \
    F(void, gtk_window_present, (void *))                                                          \
    F(void, gtk_window_destroy, (void *))                                                          \
    F(void *, gtk_css_provider_new, (void))                                                        \
    F(void, gtk_css_provider_load_from_data, (void *, const char *, ptrdiff_t))                    \
    F(void, gtk_style_context_add_provider_for_display, (void *, void *, unsigned))                \
    F(void *, gdk_display_get_default, (void))                                                     \
    F(void, g_set_prgname, (const char *))                                                         \
    F(void, g_free, (void *))                                                                      \
    F(void, g_object_unref, (void *))                                                              \
    F(void, g_main_context_wakeup, (void *))                                                       \
    F(void *, g_list_append, (void *, void *))                                                     \
    F(void, g_list_free, (void *))                                                                 \
    F(char *, g_file_get_path, (void *))                                                           \
    F(void *, gdk_pixbuf_new_from_file_at_size, (const char *, int, int, void **))                 \
    F(void *, gdk_texture_new_for_pixbuf, (void *))                                                \
    F(void, gdk_toplevel_set_icon_list, (void *, void *))                                          \
    F(void *, gtk_native_get_surface, (void *))                                                    \
    F(void *, gtk_file_chooser_native_new,                                                         \
      (const char *, void *, int, const char *, const char *))                                     \
    F(void, gtk_file_chooser_set_current_name, (void *, const char *))                             \
    F(void, gtk_file_chooser_add_filter, (void *, void *))                                         \
    F(void *, gtk_file_chooser_get_file, (void *))                                                 \
    F(void *, gtk_file_filter_new, (void))                                                         \
    F(void, gtk_file_filter_set_name, (void *, const char *))                                      \
    F(void, gtk_file_filter_add_suffix, (void *, const char *))                                    \
    F(void, gtk_native_dialog_set_modal, (void *, int))                                            \
    F(void, gtk_native_dialog_show, (void *))                                                      \
    F(int, g_main_context_iteration, (void *, int))                                                \
    F(unsigned long, g_signal_connect_data,                                                        \
      (void *, const char *, void (*)(void), void *, void *, int))                                 \
    F(void *, webkit_web_view_new, (void))                                                         \
    F(void *, webkit_web_view_get_context, (void *))                                               \
    F(void, webkit_web_context_set_cache_model, (void *, int))                                     \
    F(void *, webkit_web_view_get_user_content_manager, (void *))                                  \
    F(int, webkit_user_content_manager_register_script_message_handler,                            \
      (void *, const char *, const char *))                                                        \
    F(void, webkit_web_view_set_background_color, (void *, const VytraColor *))                    \
    F(void, webkit_web_view_load_html, (void *, const char *, const char *))                       \
    F(void, webkit_web_view_evaluate_javascript,                                                   \
      (void *, const char *, ptrdiff_t, const char *, const char *, void *, void *, void *))       \
    F(char *, jsc_value_to_string, (void *))

static struct {
    _Bool is_loaded;
    void *window;
    void *view;
    void *icon;
#define DECLARE(result, name, parameters) result(*name) parameters;
    VYTRA_FUNCTIONS(DECLARE)
#undef DECLARE
} webkit;

static _Bool load_webkit(void) {
    if (webkit.is_loaded) {
        return 1;
    }
    void *library = load_library("libwebkitgtk-6.0.so.4");
    if (library == NULL) {
        return 0;
    }
    _Bool has_all = 1;
    void *found;
    /* This also finds those of GTK, which the library needs. */
#define FIND(result, name, parameters)                                                             \
    found = function_in(library, #name);                                                           \
    memcpy(&webkit.name, &found, sizeof found);                                                    \
    has_all = has_all && found != NULL;
    VYTRA_FUNCTIONS(FIND)
#undef FIND
    if (has_all) {
        webkit.is_loaded = 1;
        /* GTK would change how the program writes and reads numbers. */
        webkit.gtk_disable_setlocale();
        (void)setlocale(LC_CTYPE, "");
    }
    return has_all;
}

static void vytra_message(void *manager, void *value, void *data) {
    (void)manager;
    (void)data;
    char *text = webkit.jsc_value_to_string(value);
    vytra_hear(text);
    webkit.g_free(text);
}

static int vytra_close_request(void *window, void *data) {
    (void)window;
    (void)data;
    vytra.is_closed = 1;
    /* `close` ends the window. */
    return 1;
}

static void vytra_page_stopped(void *view, int reason, void *data) {
    (void)view;
    (void)reason;
    (void)data;
    vytra.problem = "the page of the window stopped working";
}

static void vytra_connect(void *object, const char *signal, void (*call)(void)) {
    (void)webkit.g_signal_connect_data(object, signal, call, NULL, NULL, 0);
}

static _Bool vytra_is_first_thread(void) { return getpid() == gettid(); }

static void vytra_make(const char *title, int width, int height, const char *theme,
                       const char *icon, const char *page) {
    (void)theme;
    if (!load_webkit()) {
        vytra.problem = "WebKitGTK is not installed: look for `webkitgtk-6.0` or "
                        "`libwebkitgtk-6.0-4` in the packages of the system";
        return;
    }
    webkit.g_set_prgname(program_invocation_short_name);
    if (!webkit.gtk_init_check()) {
        vytra.problem = "there is no screen to open a window on";
        return;
    }
    if (*icon != 0) {
        /* X11 ignores one of more than 512 pixels, without a word. */
        void *picture = webkit.gdk_pixbuf_new_from_file_at_size(icon, 256, 256, NULL);
        if (picture == NULL) {
            vytra.problem = vytra_bad_icon;
            return;
        }
        webkit.icon = webkit.gdk_texture_new_for_pixbuf(picture);
        webkit.g_object_unref(picture);
    }
    webkit.window = webkit.gtk_window_new();
    webkit.view = webkit.webkit_web_view_new();
    webkit.gtk_window_set_title(webkit.window, title);
    webkit.gtk_window_set_default_size(webkit.window, width, height);
    webkit.gtk_window_set_child(webkit.window, webkit.view);
    vytra_connect(webkit.window, "close-request", (void (*)(void))vytra_close_request);
    vytra_connect(webkit.view, "web-process-terminated", (void (*)(void))vytra_page_stopped);
    /* There are no other pages to keep in memory. */
    webkit.webkit_web_context_set_cache_model(webkit.webkit_web_view_get_context(webkit.view), 0);
    /* The page itself paints it. */
    webkit.webkit_web_view_set_background_color(webkit.view, &(VytraColor){0, 0, 0, 0});
    void *manager = webkit.webkit_web_view_get_user_content_manager(webkit.view);
    vytra_connect(manager, "script-message-received::isimud", (void (*)(void))vytra_message);
    (void)webkit.webkit_user_content_manager_register_script_message_handler(manager, "isimud", NULL);
    webkit.webkit_web_view_load_html(webkit.view, page, NULL);
}

static void vytra_turn(void) { (void)webkit.g_main_context_iteration(NULL, 1); }

static void vytra_run_script(const IsimudString *script) {
    webkit.webkit_web_view_evaluate_javascript(webkit.view, script->bytes,
                                               (ptrdiff_t)script->length, NULL, NULL, NULL, NULL,
                                               NULL);
}

static void vytra_wake(void) { webkit.g_main_context_wakeup(NULL); }

static void vytra_present(void) {
    /* The color of the page until it paints itself, and the straight corners of Vytra UI. */
    char style[160];
    (void)snprintf(style, sizeof style,
                   "window, headerbar { border-radius: 0; } window { background: %s; }",
                   vytra.color);
    void *provider = webkit.gtk_css_provider_new();
    webkit.gtk_css_provider_load_from_data(provider, style, -1);
    enum { OF_A_PROGRAM = 600 };
    webkit.gtk_style_context_add_provider_for_display(webkit.gdk_display_get_default(), provider,
                                                      OF_A_PROGRAM);
    webkit.g_object_unref(provider);
    webkit.gtk_window_present(webkit.window);
    if (webkit.icon != NULL) {
        void *icons = webkit.g_list_append(NULL, webkit.icon);
        webkit.gdk_toplevel_set_icon_list(webkit.gtk_native_get_surface(webkit.window), icons);
        webkit.g_list_free(icons);
    }
}

static int vytra_response;

static void vytra_picked(void *dialog, int response, void *data) {
    (void)dialog;
    (void)data;
    vytra_response = response;
}

static char *vytra_pick(int what, char *kinds, const char *name) {
    enum { STILL_OPEN = 0, ACCEPTED = -3 };
    void *dialog = webkit.gtk_file_chooser_native_new(NULL, webkit.window, what, NULL, NULL);
    webkit.gtk_native_dialog_set_modal(dialog, 1);
    if (what == 1) {
        webkit.gtk_file_chooser_set_current_name(dialog, name);
    }
    if (*kinds != 0) {
        void *filter = webkit.gtk_file_filter_new();
        webkit.gtk_file_filter_set_name(filter, kinds);
        char *rest = NULL;
        for (char *kind = strtok_r(kinds, ";", &rest); kind != NULL;
             kind = strtok_r(NULL, ";", &rest)) {
            webkit.gtk_file_filter_add_suffix(filter, kind);
        }
        webkit.gtk_file_chooser_add_filter(dialog, filter);
        webkit.g_object_unref(filter);
    }
    vytra_response = STILL_OPEN;
    vytra_connect(dialog, "response", (void (*)(void))vytra_picked);
    webkit.gtk_native_dialog_show(dialog);
    while (vytra_response == STILL_OPEN && !vytra.is_closed && vytra.problem == NULL) {
        vytra_turn();
    }
    char *result = NULL;
    void *file = vytra_response == ACCEPTED ? webkit.gtk_file_chooser_get_file(dialog) : NULL;
    if (file != NULL) {
        char *path = webkit.g_file_get_path(file);
        result = path == NULL ? NULL : strdup(path);
        webkit.g_free(path);
        webkit.g_object_unref(file);
    }
    webkit.g_object_unref(dialog);
    return result;
}

static void vytra_end(void) {
    if (webkit.window == NULL) {
        return;
    }
    webkit.gtk_window_destroy(webkit.window);
    webkit.window = webkit.view = NULL;
    if (webkit.icon != NULL) {
        webkit.g_object_unref(webkit.icon);
        webkit.icon = NULL;
    }
    /* What is left to do for it. */
    while (webkit.g_main_context_iteration(NULL, 0)) {
    }
}
#elif defined(_WIN32)
/* WebView2, which is part of Windows 11 and comes with Edge. Its interfaces are those of COM: an
 * object starts with the address of a table of functions, whose places never change. */

/* Calls the function at a place of the table of an object. */
#define COM(object, place, types)                                                                  \
    ((HRESULT(STDMETHODCALLTYPE *) types)(*(void ***)(object))[place])

/* The places used here. The first three are the same in all. */
enum {
    COM_QUERY = 0,
    COM_KEEP = 1,
    COM_RELEASE = 2,
    ENVIRONMENT_CREATE_CONTROLLER = 3,
    CONTROLLER_PUT_VISIBLE = 4,
    CONTROLLER_PUT_BOUNDS = 6,
    CONTROLLER_MOVE_FOCUS = 12,
    CONTROLLER_MOVED = 23,
    CONTROLLER_CLOSE = 24,
    CONTROLLER_GET_VIEW = 25,
    CONTROLLER_PUT_BACKGROUND = 27,
    VIEW_GET_SETTINGS = 3,
    VIEW_NAVIGATE_TO_TEXT = 6,
    VIEW_ADD_FAILED = 25,
    VIEW_RUN_SCRIPT = 29,
    VIEW_ADD_MESSAGE = 34,
    SETTINGS_PUT_STATUS_BAR = 10,
    SETTINGS_PUT_TOOLS = 12,
    SETTINGS_PUT_BROWSER_KEYS = 24,
    MESSAGE_GET_TEXT = 5,
    FAILED_GET_KIND = 3,
    DIALOG_SHOW = 3,
    DIALOG_SET_TYPES = 4,
    DIALOG_SET_OPTIONS = 9,
    DIALOG_GET_OPTIONS = 10,
    DIALOG_SET_NAME = 15,
    DIALOG_GET_RESULT = 20,
    ITEM_GET_NAME = 5,
};

typedef struct {
    BYTE alpha, red, green, blue;
} VytraColor;

/* `--vytra-bg` of the themes. */
#define VYTRA_DARK RGB(0x10, 0x14, 0x1C)
#define VYTRA_LIGHT RGB(0xEE, 0xF2, 0xF7)

static const GUID iid_unknown = {0, 0, 0, {0xC0, 0, 0, 0, 0, 0, 0, 0x46}};
static const GUID iid_controller2 = {
    0xC979903E, 0xD4CA, 0x4228, {0x92, 0xEB, 0x47, 0xEE, 0x3F, 0xA9, 0x6E, 0xAB}};
static const GUID iid_settings3 = {
    0xFDB5AB74, 0xAF33, 0x4854, {0x84, 0xF0, 0x0A, 0x63, 0x1D, 0xEB, 0x5E, 0xBA}};

static const GUID iid_file_dialog = {
    0x42F85136, 0xDB7E, 0x439C, {0x85, 0xF1, 0xE4, 0x07, 0x5D, 0x13, 0x5F, 0xC8}};
static const GUID clsid_open_dialog = {
    0xDC1C5A9C, 0xE88A, 0x4DDE, {0xA5, 0xA1, 0x60, 0xF8, 0x2A, 0x20, 0xAE, 0xF7}};
static const GUID clsid_save_dialog = {
    0xC0B4E2F3, 0xBA21, 0x4773, {0x8D, 0xBA, 0x33, 0x5E, 0xC9, 0x46, 0xEB, 0x8B}};

/* What WebView2 calls: an object with one function of its own. */
typedef struct {
    const void *const *functions;
    GUID kind;
} VytraHandler;

#define VYTRA_WINDOWS(F)                                                                           \
    F(user32, ATOM, RegisterClassExW, (const WNDCLASSEXW *))                                       \
    F(user32, HWND, CreateWindowExW,                                                               \
      (DWORD, LPCWSTR, LPCWSTR, DWORD, int, int, int, int, HWND, HMENU, HINSTANCE, LPVOID))        \
    F(user32, LRESULT, DefWindowProcW, (HWND, UINT, WPARAM, LPARAM))                               \
    F(user32, BOOL, DestroyWindow, (HWND))                                                         \
    F(user32, BOOL, ShowWindow, (HWND, int))                                                       \
    F(user32, BOOL, SetForegroundWindow, (HWND))                                                   \
    F(user32, BOOL, SetWindowPos, (HWND, HWND, int, int, int, int, UINT))                          \
    F(user32, BOOL, GetClientRect, (HWND, LPRECT))                                                 \
    F(user32, BOOL, AdjustWindowRectEx, (LPRECT, DWORD, BOOL, DWORD))                              \
    F(user32, BOOL, GetMessageW, (LPMSG, HWND, UINT, UINT))                                        \
    F(user32, BOOL, PeekMessageW, (LPMSG, HWND, UINT, UINT, UINT))                                 \
    F(user32, BOOL, TranslateMessage, (const MSG *))                                               \
    F(user32, LRESULT, DispatchMessageW, (const MSG *))                                            \
    F(user32, HCURSOR, LoadCursorW, (HINSTANCE, LPCWSTR))                                          \
    F(user32, HICON, LoadIconW, (HINSTANCE, LPCWSTR))                                              \
    F(user32, BOOL, PostMessageW, (HWND, UINT, WPARAM, LPARAM))                                    \
    F(user32, LRESULT, SendMessageW, (HWND, UINT, WPARAM, LPARAM))                                 \
    F(user32, int, FillRect, (HDC, const RECT *, HBRUSH))                                          \
    F(user32, HICON, CreateIconFromResourceEx, (PBYTE, DWORD, BOOL, DWORD, int, int, UINT))        \
    F(user32, BOOL, DestroyIcon, (HICON))                                                          \
    F(gdi32, HBRUSH, CreateSolidBrush, (COLORREF))                                                 \
    F(gdi32, BOOL, DeleteObject, (HGDIOBJ))                                                        \
    F(ole32, HRESULT, CoCreateInstance, (const GUID *, void *, DWORD, const GUID *, void **))      \
    F(ole32, HRESULT, CoInitializeEx, (LPVOID, DWORD))                                             \
    F(ole32, void, CoTaskMemFree, (LPVOID))

typedef HRESULT(STDMETHODCALLTYPE *VytraStart)(BOOLEAN, int, LPCWSTR, void *, VytraHandler *);

static struct {
    _Bool is_loaded;
    DWORD first_thread;
    VytraStart start;
    HWND window;
    void *controller;
    void *view;
    wchar_t *page;
    HBRUSH background;
    HICON icon;
#define DECLARE(library, result, name, parameters) result(WINAPI *name) parameters;
    VYTRA_WINDOWS(DECLARE)
#undef DECLARE
    /* Only in Windows 10 and later. */
    UINT(WINAPI *GetDpiForSystem)(void);
    BOOL(WINAPI *SetProcessDpiAwarenessContext)(HANDLE);
} webview;

__attribute__((constructor)) static void note_first_thread(void) {
    webview.first_thread = GetCurrentThreadId();
}

static _Bool vytra_is_first_thread(void) { return GetCurrentThreadId() == webview.first_thread; }

static wchar_t *vytra_wide(const char *text, int64_t length) {
    int count = MultiByteToWideChar(CP_UTF8, 0, text, (int)length, NULL, 0);
    wchar_t *wide = vytra_memory(((size_t)count + 1) * sizeof *wide);
    MultiByteToWideChar(CP_UTF8, 0, text, (int)length, wide, count);
    return wide;
}

static HRESULT STDMETHODCALLTYPE handler_query(VytraHandler *self, const GUID *kind, void **found) {
    if (memcmp(kind, &iid_unknown, sizeof *kind) == 0 ||
        memcmp(kind, &self->kind, sizeof *kind) == 0) {
        *found = self;
        return S_OK;
    }
    *found = NULL;
    return E_NOINTERFACE;
}

/* They are never freed, so nothing counts who uses them. */
static ULONG STDMETHODCALLTYPE handler_count(VytraHandler *self) {
    (void)self;
    return 1;
}

static void vytra_fill(void) {
    RECT area;
    if (webview.controller != NULL && webview.GetClientRect(webview.window, &area)) {
        (void)COM(webview.controller, CONTROLLER_PUT_BOUNDS, (void *, RECT))(webview.controller,
                                                                             area);
    }
}

static LRESULT CALLBACK vytra_window(HWND window, UINT message, WPARAM first, LPARAM second) {
    enum { DPI_CHANGED = 0x02E0 };
    switch (message) {
    case WM_CLOSE:
        /* `close` ends the window. */
        vytra.is_closed = 1;
        return 0;
    case WM_ERASEBKGND: {
        /* The color of the page, until it paints itself. */
        RECT area;
        if (webview.background == NULL || !webview.GetClientRect(window, &area)) {
            return 0;
        }
        webview.FillRect((HDC)first, &area, webview.background);
        return 1;
    }
    case WM_SIZE:
        vytra_fill();
        return 0;
    case WM_MOVE:
        if (webview.controller != NULL) {
            (void)COM(webview.controller, CONTROLLER_MOVED, (void *))(webview.controller);
        }
        return 0;
    case WM_SETFOCUS:
        if (webview.controller != NULL) {
            (void)COM(webview.controller, CONTROLLER_MOVE_FOCUS, (void *, int))(webview.controller,
                                                                                0);
        }
        return 0;
    case DPI_CHANGED: {
        const RECT *area = (const RECT *)second;
        webview.SetWindowPos(window, NULL, area->left, area->top, area->right - area->left,
                             area->bottom - area->top, SWP_NOZORDER | SWP_NOACTIVATE);
        return 0;
    }
    default:
        return webview.DefWindowProcW(window, message, first, second);
    }
}

static HRESULT STDMETHODCALLTYPE vytra_message(VytraHandler *self, void *view, void *event) {
    (void)self;
    (void)view;
    wchar_t *wide = NULL;
    if (COM(event, MESSAGE_GET_TEXT, (void *, wchar_t **))(event, &wide) == S_OK && wide != NULL) {
        int size = WideCharToMultiByte(CP_UTF8, 0, wide, -1, NULL, 0, NULL, NULL);
        char *text = vytra_memory((size_t)size + 1);
        WideCharToMultiByte(CP_UTF8, 0, wide, -1, text, size, NULL, NULL);
        vytra_hear(text);
        free(text);
        webview.CoTaskMemFree(wide);
    }
    return S_OK;
}

static HRESULT STDMETHODCALLTYPE vytra_failed(VytraHandler *self, void *view, void *event) {
    (void)self;
    (void)view;
    enum { BROWSER_ENDED = 0, PAGE_ENDED = 1 };
    int kind = BROWSER_ENDED;
    (void)COM(event, FAILED_GET_KIND, (void *, int *))(event, &kind);
    /* The others start again by themselves. */
    if (kind == BROWSER_ENDED || kind == PAGE_ENDED) {
        vytra.problem = "the page of the window stopped working";
    }
    return S_OK;
}

#define HANDLER(name, call, ...)                                                                   \
    static const void *const name##_functions[] = {(const void *)handler_query,                    \
                                                   (const void *)handler_count,                    \
                                                   (const void *)handler_count,                    \
                                                   (const void *)(call)};                          \
    static VytraHandler name = {name##_functions, __VA_ARGS__}

HANDLER(on_message, vytra_message,
        {0x57213F19, 0x00E6, 0x49FA, {0x8E, 0x07, 0x89, 0x8E, 0xA0, 0x1E, 0xCB, 0xD2}});
HANDLER(on_failed, vytra_failed,
        {0x79E0AEA4, 0x990B, 0x42D9, {0xAA, 0x1D, 0x0F, 0xCC, 0x2E, 0x5B, 0xC7, 0xF1}});

static const char no_webview[] = "WebView2 could not start";

static HRESULT STDMETHODCALLTYPE vytra_controller(VytraHandler *self, HRESULT code,
                                                  void *controller) {
    (void)self;
    if (FAILED(code) || controller == NULL) {
        vytra.problem = no_webview;
        return S_OK;
    }
    (void)COM(controller, COM_KEEP, (void *))(controller);
    webview.controller = controller;
    /* Until the window is. If it does not know when this changes, it paints nothing. */
    (void)COM(controller, CONTROLLER_PUT_VISIBLE, (void *, BOOL))(controller, FALSE);
    void *view = NULL;
    (void)COM(controller, CONTROLLER_GET_VIEW, (void *, void **))(controller, &view);
    if (view == NULL) {
        vytra.problem = no_webview;
        return S_OK;
    }
    webview.view = view;
    void *newer = NULL;
    if (COM(controller, COM_QUERY, (void *, const GUID *, void **))(controller, &iid_controller2,
                                                                    &newer) == S_OK) {
        /* The page itself paints it. */
        (void)COM(newer, CONTROLLER_PUT_BACKGROUND, (void *, VytraColor))(newer,
                                                                          (VytraColor){0, 0, 0, 0});
        (void)COM(newer, COM_RELEASE, (void *))(newer);
    }
    void *settings = NULL;
    if (COM(view, VIEW_GET_SETTINGS, (void *, void **))(view, &settings) == S_OK) {
        (void)COM(settings, SETTINGS_PUT_STATUS_BAR, (void *, BOOL))(settings, FALSE);
        (void)COM(settings, SETTINGS_PUT_TOOLS, (void *, BOOL))(settings, FALSE);
        if (COM(settings, COM_QUERY, (void *, const GUID *, void **))(settings, &iid_settings3,
                                                                      &newer) == S_OK) {
            /* F5 would load the page again. */
            (void)COM(newer, SETTINGS_PUT_BROWSER_KEYS, (void *, BOOL))(newer, FALSE);
            (void)COM(newer, COM_RELEASE, (void *))(newer);
        }
        (void)COM(settings, COM_RELEASE, (void *))(settings);
    }
    int64_t token = 0;
    (void)COM(view, VIEW_ADD_MESSAGE, (void *, VytraHandler *, int64_t *))(view, &on_message,
                                                                           &token);
    (void)COM(view, VIEW_ADD_FAILED, (void *, VytraHandler *, int64_t *))(view, &on_failed, &token);
    vytra_fill();
    if (FAILED(COM(view, VIEW_NAVIGATE_TO_TEXT, (void *, const wchar_t *))(view, webview.page))) {
        vytra.problem = no_webview;
    }
    return S_OK;
}

HANDLER(on_controller, vytra_controller,
        {0x6C4819F3, 0xC9B7, 0x4260, {0x81, 0x27, 0xC9, 0xF5, 0xBD, 0xE7, 0xF6, 0x8C}});

static HRESULT STDMETHODCALLTYPE vytra_environment(VytraHandler *self, HRESULT code,
                                                   void *environment) {
    (void)self;
    if (FAILED(code) || environment == NULL ||
        FAILED(COM(environment, ENVIRONMENT_CREATE_CONTROLLER, (void *, HWND, VytraHandler *))(
            environment, webview.window, &on_controller))) {
        vytra.problem = no_webview;
    }
    return S_OK;
}

HANDLER(on_environment, vytra_environment,
        {0x4E8A3389, 0xC9D8, 0x4BD2, {0xB6, 0xB5, 0x12, 0x4F, 0xEE, 0x6C, 0xC1, 0x4D}});

/* Finds the WebView2 that is installed, as its own loader does, for all users or for this one. */
static VytraStart find_webview2(void) {
#if defined(__aarch64__) || defined(_M_ARM64)
    static const wchar_t file[] = L"\\EBWebView\\arm64\\EmbeddedBrowserWebView.dll";
#else
    static const wchar_t file[] = L"\\EBWebView\\x64\\EmbeddedBrowserWebView.dll";
#endif
    static const wchar_t key[] = L"SOFTWARE\\Microsoft\\EdgeUpdate\\ClientState\\"
                                 L"{F3017226-FE2A-4295-8BDF-00C3A9A7E4C5}";
    const HKEY roots[] = {HKEY_LOCAL_MACHINE, HKEY_CURRENT_USER};
    for (size_t i = 0; i < sizeof roots / sizeof *roots; i++) {
        HKEY found;
        if (RegOpenKeyExW(roots[i], key, 0, KEY_READ | KEY_WOW64_32KEY, &found) != ERROR_SUCCESS) {
            continue;
        }
        wchar_t path[1024];
        DWORD size = sizeof path - sizeof file;
        LSTATUS code = RegGetValueW(found, NULL, L"EBWebView", RRF_RT_REG_SZ, NULL, path, &size);
        RegCloseKey(found);
        if (code != ERROR_SUCCESS) {
            continue;
        }
        wcscat(path, file);
        HMODULE library = LoadLibraryExW(path, NULL, LOAD_WITH_ALTERED_SEARCH_PATH);
        void *start = library == NULL
                          ? NULL
                          : function_in(library, "CreateWebViewEnvironmentWithOptionsInternal");
        if (start != NULL) {
            VytraStart result;
            memcpy(&result, &start, sizeof start);
            return result;
        }
    }
    return NULL;
}

static _Bool load_webview(void) {
    if (webview.is_loaded) {
        return 1;
    }
    void *user32 = load_library("user32.dll");
    void *ole32 = load_library("ole32.dll");
    void *gdi32 = load_library("gdi32.dll");
    if (user32 == NULL || ole32 == NULL || gdi32 == NULL) {
        return 0;
    }
    _Bool has_all = 1;
    void *found;
#define FIND(library, result, name, parameters)                                                    \
    found = function_in(library, #name);                                                           \
    memcpy(&webview.name, &found, sizeof found);                                                   \
    has_all = has_all && found != NULL;
    VYTRA_WINDOWS(FIND)
#undef FIND
    found = function_in(user32, "GetDpiForSystem");
    memcpy(&webview.GetDpiForSystem, &found, sizeof found);
    found = function_in(user32, "SetProcessDpiAwarenessContext");
    memcpy(&webview.SetProcessDpiAwarenessContext, &found, sizeof found);
    webview.start = find_webview2();
    webview.is_loaded = has_all && webview.start != NULL;
    return webview.is_loaded;
}

/* Gives the window the colors of its theme, before the page has them. */
static void vytra_paint(const char *theme) {
    BOOL is_dark = strcmp(theme, "light") != 0;
    if (strcmp(theme, "auto") == 0) {
        DWORD is_light = 1;
        DWORD size = sizeof is_light;
        (void)RegGetValueW(HKEY_CURRENT_USER,
                           L"SOFTWARE\\Microsoft\\Windows\\CurrentVersion\\Themes\\Personalize",
                           L"AppsUseLightTheme", RRF_RT_REG_DWORD, NULL, &is_light, &size);
        is_dark = !is_light;
    }
    webview.background = webview.CreateSolidBrush(strcmp(theme, "oled") == 0 ? RGB(0, 0, 0)
                                                  : is_dark                  ? VYTRA_DARK
                                                                             : VYTRA_LIGHT);
    void *library = load_library("dwmapi.dll");
    void *found = library == NULL ? NULL : function_in(library, "DwmSetWindowAttribute");
    if (found != NULL) {
        enum { USE_DARK_BORDER = 20, CORNERS = 33, STRAIGHT = 1 };
        HRESULT(WINAPI * set)(HWND, DWORD, LPCVOID, DWORD);
        memcpy(&set, &found, sizeof found);
        (void)set(webview.window, USE_DARK_BORDER, &is_dark, sizeof is_dark);
        /* As Vytra UI has them. Windows 10 has no others, and does not know this. */
        const int corners = STRAIGHT;
        (void)set(webview.window, CORNERS, &corners, sizeof corners);
    }
}

static HICON vytra_icon(const char *path) {
    wchar_t *name = vytra_wide(path, (int64_t)strlen(path));
    FILE *file = _wfopen(name, L"rb");
    free(name);
    if (file == NULL) {
        return NULL;
    }
    enum { MOST = 16 << 20 };
    BYTE *bytes = vytra_memory(MOST);
    size_t size = fread(bytes, 1, MOST, file);
    fclose(file);
    static const BYTE png[] = {0x89, 'P', 'N', 'G'};
    HICON icon = NULL;
    if (size > sizeof png && size < MOST && memcmp(bytes, png, sizeof png) == 0) {
        icon = webview.CreateIconFromResourceEx(bytes, (DWORD)size, TRUE, 0x00030000, 0, 0, 0);
    }
    free(bytes);
    return icon;
}

/* Where WebView2 keeps its files: a folder of the user for this program. The caller frees it. */
static wchar_t *vytra_folder(void) {
    wchar_t program[1024];
    DWORD length = GetModuleFileNameW(NULL, program, 1024);
    const wchar_t *name = length == 0 || length == 1024 ? NULL : wcsrchr(program, L'\\');
    name = name == NULL ? L"\\Isimud" : name;
    DWORD size = GetEnvironmentVariableW(L"LOCALAPPDATA", NULL, 0);
    if (size == 0) {
        return NULL;
    }
    static const wchar_t end[] = L".WebView2";
    wchar_t *folder = vytra_memory((size + wcslen(name)) * sizeof *folder + sizeof end);
    (void)GetEnvironmentVariableW(L"LOCALAPPDATA", folder, size);
    wcscat(folder, name);
    wcscat(folder, end);
    return folder;
}

static void vytra_make(const char *title, int width, int height, const char *theme,
                       const char *icon, const char *page) {
    if (!load_webview()) {
        vytra.problem = "WebView2 is not installed: get its `Evergreen` version from "
                        "https://developer.microsoft.com/microsoft-edge/webview2";
        return;
    }
    if (*icon != 0) {
        webview.icon = vytra_icon(icon);
        if (webview.icon == NULL) {
            vytra.problem = vytra_bad_icon;
            return;
        }
    }
    if (webview.SetProcessDpiAwarenessContext != NULL) {
        /* Sharp on each screen. */
        (void)webview.SetProcessDpiAwarenessContext((HANDLE)(intptr_t)-4);
    }
    /* 2 is a thread with a window. */
    (void)webview.CoInitializeEx(NULL, 2);
    static const wchar_t kind[] = L"IsimudVytra";
    HINSTANCE program = GetModuleHandleW(NULL);
    WNDCLASSEXW class = {.cbSize = sizeof class,
                         .lpfnWndProc = vytra_window,
                         .hInstance = program,
                         .lpszClassName = kind};
    class.hCursor = webview.LoadCursorW(NULL, (LPCWSTR)(uintptr_t)32512);
    /* The icon of the program, or that of any other. */
    class.hIcon = webview.LoadIconW(program, (LPCWSTR)(uintptr_t)1);
    if (class.hIcon == NULL) {
        class.hIcon = webview.LoadIconW(NULL, (LPCWSTR)(uintptr_t)32512);
    }
    /* Fails if there was a window before, which is fine. */
    (void)webview.RegisterClassExW(&class);
    int dpi = webview.GetDpiForSystem == NULL ? 96 : (int)webview.GetDpiForSystem();
    RECT area = {0, 0, MulDiv(width, dpi, 96), MulDiv(height, dpi, 96)};
    (void)webview.AdjustWindowRectEx(&area, WS_OVERLAPPEDWINDOW, FALSE, 0);
    wchar_t *name = vytra_wide(title, (int64_t)strlen(title));
    webview.window = webview.CreateWindowExW(0, kind, name, WS_OVERLAPPEDWINDOW, CW_USEDEFAULT,
                                             CW_USEDEFAULT, area.right - area.left,
                                             area.bottom - area.top, NULL, NULL, program, NULL);
    free(name);
    if (webview.window == NULL) {
        vytra.problem = "there is no screen to open a window on";
        return;
    }
    vytra_paint(theme);
    if (webview.icon != NULL) {
        webview.SendMessageW(webview.window, WM_SETICON, ICON_SMALL, (LPARAM)webview.icon);
        webview.SendMessageW(webview.window, WM_SETICON, ICON_BIG, (LPARAM)webview.icon);
    }
    webview.page = vytra_wide(page, (int64_t)strlen(page));
    wchar_t *folder = vytra_folder();
    if (FAILED(webview.start(TRUE, 0, folder, NULL, &on_environment))) {
        vytra.problem = no_webview;
    }
    free(folder);
}

static void vytra_turn(void) {
    MSG message;
    if (webview.GetMessageW(&message, NULL, 0, 0) <= 0) {
        vytra.is_closed = 1;
        return;
    }
    webview.TranslateMessage(&message);
    webview.DispatchMessageW(&message);
}

static void vytra_run_script(const IsimudString *script) {
    wchar_t *wide = vytra_wide(script->bytes, script->length);
    (void)COM(webview.view, VIEW_RUN_SCRIPT, (void *, const wchar_t *, void *))(webview.view, wide,
                                                                                NULL);
    free(wide);
}

static void vytra_present(void) {
    webview.ShowWindow(webview.window, SW_SHOWNORMAL);
    webview.SetForegroundWindow(webview.window);
    vytra_fill();
    (void)COM(webview.controller, CONTROLLER_PUT_VISIBLE, (void *, BOOL))(webview.controller, TRUE);
    (void)COM(webview.controller, CONTROLLER_MOVE_FOCUS, (void *, int))(webview.controller, 0);
}

static void vytra_wake(void) { webview.PostMessageW(webview.window, WM_NULL, 0, 0); }

static char *vytra_pick(int what, char *kinds, const char *name) {
    enum { FOLDERS = 0x20, FILES_OF_THE_SYSTEM = 0x40, IN_THIS_PROCESS = 1 };
    void *dialog = NULL;
    if (FAILED(webview.CoCreateInstance(what == 1 ? &clsid_save_dialog : &clsid_open_dialog, NULL,
                                        IN_THIS_PROCESS, &iid_file_dialog, &dialog))) {
        return NULL;
    }
    DWORD options = 0;
    (void)COM(dialog, DIALOG_GET_OPTIONS, (void *, DWORD *))(dialog, &options);
    (void)COM(dialog, DIALOG_SET_OPTIONS, (void *, DWORD))(
        dialog, options | FILES_OF_THE_SYSTEM | (what == 2 ? FOLDERS : 0));
    if (what == 1 && *name != 0) {
        wchar_t *wide = vytra_wide(name, (int64_t)strlen(name));
        (void)COM(dialog, DIALOG_SET_NAME, (void *, const wchar_t *))(dialog, wide);
        free(wide);
    }
    if (*kinds != 0) {
        /* `png;jpg` becomes `*.png;*.jpg`. */
        IsimudString *pattern = text_of("*.");
        for (const char *at = kinds; *at != 0; at++) {
            const char piece[] = {*at, 0};
            pattern = isimud_rt_string_append(pattern, text_of(*at == ';' ? ";*." : piece));
        }
        wchar_t *wide = vytra_wide(pattern->bytes, pattern->length);
        isimud_rt_string_release(pattern);
        const wchar_t *const type[] = {wide, wide};
        (void)COM(dialog, DIALOG_SET_TYPES, (void *, UINT, const void *))(dialog, 1, type);
        free(wide);
    }
    char *result = NULL;
    void *item = NULL;
    if (COM(dialog, DIALOG_SHOW, (void *, HWND))(dialog, webview.window) == S_OK &&
        COM(dialog, DIALOG_GET_RESULT, (void *, void **))(dialog, &item) == S_OK) {
        wchar_t *path = NULL;
        const int path_of_a_file = (int)0x80058000;
        if (COM(item, ITEM_GET_NAME, (void *, int, wchar_t **))(item, path_of_a_file, &path) ==
                S_OK &&
            path != NULL) {
            int size = WideCharToMultiByte(CP_UTF8, 0, path, -1, NULL, 0, NULL, NULL);
            result = vytra_memory((size_t)size + 1);
            WideCharToMultiByte(CP_UTF8, 0, path, -1, result, size, NULL, NULL);
            webview.CoTaskMemFree(path);
        }
        (void)COM(item, COM_RELEASE, (void *))(item);
    }
    (void)COM(dialog, COM_RELEASE, (void *))(dialog);
    return result;
}

static void vytra_end(void) {
    if (webview.view != NULL) {
        (void)COM(webview.view, COM_RELEASE, (void *))(webview.view);
        webview.view = NULL;
    }
    if (webview.controller != NULL) {
        (void)COM(webview.controller, CONTROLLER_CLOSE, (void *))(webview.controller);
        (void)COM(webview.controller, COM_RELEASE, (void *))(webview.controller);
        webview.controller = NULL;
    }
    if (webview.window != NULL) {
        webview.DestroyWindow(webview.window);
        webview.window = NULL;
        MSG message;
        while (webview.PeekMessageW(&message, NULL, 0, 0, PM_REMOVE)) {
            webview.DispatchMessageW(&message);
        }
    }
    free(webview.page);
    webview.page = NULL;
    if (webview.background != NULL) {
        webview.DeleteObject(webview.background);
        webview.background = NULL;
    }
    if (webview.icon != NULL) {
        webview.DestroyIcon(webview.icon);
        webview.icon = NULL;
    }
}
#elif defined(__APPLE__)
/* WKWebView, through the functions of Objective-C that C can call. */
typedef struct {
    double x, y;
} VytraPoint;

typedef struct {
    double x, y, width, height;
} VytraArea;

#define VYTRA_OBJC(F)                                                                              \
    F(void *, objc_getClass, (const char *))                                                       \
    F(void *, objc_getProtocol, (const char *))                                                    \
    F(void *, sel_registerName, (const char *))                                                    \
    F(void *, objc_allocateClassPair, (void *, const char *, size_t))                              \
    F(void, objc_registerClassPair, (void *))                                                      \
    F(signed char, class_addMethod, (void *, void *, void (*)(void), const char *))                \
    F(signed char, class_addProtocol, (void *, void *))                                            \
    F(void *, objc_autoreleasePoolPush, (void))                                                    \
    F(void, objc_autoreleasePoolPop, (void *))                                                     \
    F(void, objc_msgSend, (void))

static struct {
    _Bool is_loaded;
    void *app;
    void *window;
    void *view;
    void *delegate;
#define DECLARE(result, name, parameters) result(*name) parameters;
    VYTRA_OBJC(DECLARE)
#undef DECLARE
} cocoa;

/* Sends a message. The types must be exactly those of the method. */
#define SEND(result, types, object, name, ...)                                                     \
    ((result(*) types)cocoa.objc_msgSend)(object, cocoa.sel_registerName(name), __VA_ARGS__)
#define CLASS(name) cocoa.objc_getClass(name)

static void *cocoa_ask(void *object, const char *name) {
    return ((void *(*)(void *, void *))cocoa.objc_msgSend)(object, cocoa.sel_registerName(name));
}

static void cocoa_give(void *object, const char *name, void *value) {
    SEND(void, (void *, void *, void *), object, name, value);
}

static void cocoa_set(void *object, const char *name, signed char value) {
    SEND(void, (void *, void *, signed char), object, name, value);
}

static void *cocoa_text(const char *text) {
    return SEND(void *, (void *, void *, const char *), CLASS("NSString"),
                "stringWithUTF8String:", text);
}

/* `turn` waits for an event of the window, so what the page says makes one. */
static void cocoa_wake(void) {
    enum { OF_THE_PROGRAM = 15 };
    void *event =
        SEND(void *,
             (void *, void *, unsigned long, VytraPoint, unsigned long, double, long, void *, short,
              long, long),
             CLASS("NSEvent"),
             "otherEventWithType:location:modifierFlags:timestamp:windowNumber:context:subtype:"
             "data1:data2:",
             OF_THE_PROGRAM, (VytraPoint){0, 0}, 0, 0, 0, NULL, 0, 0, 0);
    SEND(void, (void *, void *, void *, signed char), cocoa.app, "postEvent:atStart:", event, 0);
}

static void vytra_message(void *self, void *name, void *controller, void *message) {
    (void)self;
    (void)name;
    (void)controller;
    vytra_hear((const char *)cocoa_ask(cocoa_ask(message, "body"), "UTF8String"));
    cocoa_wake();
}

static signed char vytra_should_close(void *self, void *name, void *window) {
    (void)self;
    (void)name;
    (void)window;
    vytra.is_closed = 1;
    cocoa_wake();
    /* `close` ends the window. */
    return 0;
}

static void vytra_page_stopped(void *self, void *name, void *view) {
    (void)self;
    (void)name;
    (void)view;
    vytra.problem = "the page of the window stopped working";
    cocoa_wake();
}

static void vytra_woken(void *self, void *name, void *nothing) {
    (void)self;
    (void)name;
    (void)nothing;
    cocoa_wake();
}

/* Only the first thread can make events. */
static void vytra_wake(void) {
    SEND(void, (void *, void *, void *, void *, signed char), cocoa.delegate,
         "performSelectorOnMainThread:withObject:waitUntilDone:", cocoa.sel_registerName("wake:"),
         NULL, 0);
}

static _Bool load_cocoa(void) {
    if (cocoa.is_loaded) {
        return 1;
    }
    void *objc = load_library("/usr/lib/libobjc.A.dylib");
    if (objc == NULL ||
        load_library("/System/Library/Frameworks/AppKit.framework/AppKit") == NULL ||
        load_library("/System/Library/Frameworks/WebKit.framework/WebKit") == NULL) {
        return 0;
    }
    _Bool has_all = 1;
    void *found;
#define FIND(result, name, parameters)                                                             \
    found = function_in(objc, #name);                                                              \
    memcpy(&cocoa.name, &found, sizeof found);                                                     \
    has_all = has_all && found != NULL;
    VYTRA_OBJC(FIND)
#undef FIND
    if (!has_all) {
        return 0;
    }
    void *class = cocoa.objc_allocateClassPair(CLASS("NSObject"), "IsimudVytra", 0);
    if (class == NULL) {
        return 0;
    }
    const struct {
        const char *name;
        void (*call)(void);
        const char *types;
    } methods[] = {
        {"userContentController:didReceiveScriptMessage:", (void (*)(void))vytra_message, "v@:@@"},
        {"windowShouldClose:", (void (*)(void))vytra_should_close, "c@:@"},
        {"wake:", (void (*)(void))vytra_woken, "v@:@"},
        {"webViewWebContentProcessDidTerminate:", (void (*)(void))vytra_page_stopped, "v@:@"},
    };
    for (size_t i = 0; i < sizeof methods / sizeof *methods; i++) {
        (void)cocoa.class_addMethod(class, cocoa.sel_registerName(methods[i].name), methods[i].call,
                                    methods[i].types);
    }
    void *protocol = cocoa.objc_getProtocol("WKScriptMessageHandler");
    if (protocol != NULL) {
        (void)cocoa.class_addProtocol(class, protocol);
    }
    cocoa.objc_registerClassPair(class);
    cocoa.delegate = cocoa_ask(class, "new");
    cocoa.app = cocoa_ask(CLASS("NSApplication"), "sharedApplication");
    cocoa.is_loaded = cocoa.app != NULL;
    return cocoa.is_loaded;
}

static void *vytra_menu(void *bar, const char *title) {
    void *item = cocoa_ask(CLASS("NSMenuItem"), "new");
    void *menu = SEND(void *, (void *, void *, void *), cocoa_ask(CLASS("NSMenu"), "alloc"),
                      "initWithTitle:", cocoa_text(title));
    cocoa_give(item, "setSubmenu:", menu);
    cocoa_give(bar, "addItem:", item);
    return menu;
}

/* macOS gives the keys of a program, such as those to copy and paste, only through its menu. */
static void vytra_menus(void) {
    void *bar = cocoa_ask(CLASS("NSMenu"), "new");
    void *program = vytra_menu(bar, "");
    void *edit = vytra_menu(bar, "Edit");
    const struct {
        void *menu;
        const char *title, *action, *key;
    } items[] = {
        {program, "Close", "performClose:", "w"}, {program, "Quit", "performClose:", "q"},
        {edit, "Undo", "undo:", "z"},             {edit, "Redo", "redo:", "Z"},
        {edit, "Cut", "cut:", "x"},               {edit, "Copy", "copy:", "c"},
        {edit, "Paste", "paste:", "v"},           {edit, "Select All", "selectAll:", "a"},
    };
    for (size_t i = 0; i < sizeof items / sizeof *items; i++) {
        (void)SEND(void *, (void *, void *, void *, void *, void *), items[i].menu,
                   "addItemWithTitle:action:keyEquivalent:", cocoa_text(items[i].title),
                   cocoa.sel_registerName(items[i].action), cocoa_text(items[i].key));
    }
    cocoa_give(cocoa.app, "setMainMenu:", bar);
}

/* The system has it, but shows it only to programs that do not ask for POSIX. */
extern int pthread_main_np(void);

static _Bool vytra_is_first_thread(void) { return pthread_main_np() != 0; }

static void vytra_make(const char *title, int width, int height, const char *theme,
                       const char *icon, const char *page) {
    if (!load_cocoa()) {
        vytra.problem = "the WebKit of macOS could not start";
        return;
    }
    void *pool = cocoa.objc_autoreleasePoolPush();
    /* A program with a place in the Dock, although it is not in a bundle. */
    (void)SEND(signed char, (void *, void *, long), cocoa.app, "setActivationPolicy:", 0);
    if (*icon != 0) {
        void *picture = SEND(void *, (void *, void *, void *), cocoa_ask(CLASS("NSImage"), "alloc"),
                             "initWithContentsOfFile:", cocoa_text(icon));
        if (picture == NULL) {
            vytra.problem = vytra_bad_icon;
            cocoa.objc_autoreleasePoolPop(pool);
            return;
        }
        cocoa_give(cocoa.app, "setApplicationIconImage:", picture);
        (void)cocoa_ask(picture, "release");
    }
    vytra_menus();
    (void)cocoa_ask(cocoa.app, "finishLaunching");
    enum { TITLED = 1, CLOSABLE = 2, MINIATURIZABLE = 4, RESIZABLE = 8, BUFFERED = 2 };
    VytraArea area = {0, 0, width, height};
    cocoa.window = SEND(void *, (void *, void *, VytraArea, unsigned long, unsigned long, signed char),
                        cocoa_ask(CLASS("NSWindow"), "alloc"),
                        "initWithContentRect:styleMask:backing:defer:", area,
                        TITLED | CLOSABLE | MINIATURIZABLE | RESIZABLE, BUFFERED, 0);
    void *settings = cocoa_ask(CLASS("WKWebViewConfiguration"), "new");
    cocoa.view =
        SEND(void *, (void *, void *, VytraArea, void *), cocoa_ask(CLASS("WKWebView"), "alloc"),
             "initWithFrame:configuration:", area, settings);
    if (cocoa.window == NULL || cocoa.view == NULL) {
        vytra.problem = "there is no screen to open a window on";
    } else {
        cocoa_set(cocoa.window, "setReleasedWhenClosed:", 0);
        cocoa_give(cocoa.window, "setTitle:", cocoa_text(title));
        cocoa_give(cocoa.window, "setDelegate:", cocoa.delegate);
        if (strcmp(theme, "auto") != 0) {
            const char *name =
                strcmp(theme, "light") == 0 ? "NSAppearanceNameAqua" : "NSAppearanceNameDarkAqua";
            cocoa_give(cocoa.window, "setAppearance:",
                       SEND(void *, (void *, void *, void *), CLASS("NSAppearance"),
                            "appearanceNamed:", cocoa_text(name)));
        }
        SEND(void, (void *, void *, void *, void *),
             cocoa_ask(cocoa_ask(cocoa.view, "configuration"), "userContentController"),
             "addScriptMessageHandler:name:", cocoa.delegate, cocoa_text("isimud"));
        cocoa_give(cocoa.view, "setNavigationDelegate:", cocoa.delegate);
        cocoa_give(cocoa.window, "setContentView:", cocoa.view);
        /* Or macOS gives the focus to the first field. */
        cocoa_give(cocoa.window, "setInitialFirstResponder:", cocoa.view);
        (void)cocoa_ask(cocoa.window, "center");
        (void)SEND(void *, (void *, void *, void *, void *), cocoa.view, "loadHTMLString:baseURL:",
                   cocoa_text(page), NULL);
    }
    (void)cocoa_ask(settings, "release");
    cocoa.objc_autoreleasePoolPop(pool);
}

/* Handles one event, and waits for it until a date. Says whether there was one. */
static _Bool vytra_event(const char *until) {
    void *pool = cocoa.objc_autoreleasePoolPush();
    void *event = SEND(void *, (void *, void *, unsigned long, void *, void *, signed char),
                       cocoa.app, "nextEventMatchingMask:untilDate:inMode:dequeue:", ~0UL,
                       cocoa_ask(CLASS("NSDate"), until), cocoa_text("kCFRunLoopDefaultMode"), 1);
    if (event != NULL) {
        cocoa_give(cocoa.app, "sendEvent:", event);
    }
    cocoa.objc_autoreleasePoolPop(pool);
    return event != NULL;
}

static void vytra_turn(void) { (void)vytra_event("distantFuture"); }

static void vytra_run_script(const IsimudString *script) {
    enum { UTF8 = 4 };
    void *text = SEND(void *, (void *, void *, const char *, unsigned long, unsigned long),
                      cocoa_ask(CLASS("NSString"), "alloc"), "initWithBytes:length:encoding:",
                      script->bytes, (unsigned long)script->length, UTF8);
    SEND(void, (void *, void *, void *, void *), cocoa.view,
         "evaluateJavaScript:completionHandler:", text, NULL);
    (void)cocoa_ask(text, "release");
}

static void vytra_present(void) {
    (void)SEND(signed char, (void *, void *, void *), cocoa.window,
               "makeFirstResponder:", cocoa.view);
    cocoa_give(cocoa.window, "makeKeyAndOrderFront:", NULL);
    cocoa_set(cocoa.app, "activateIgnoringOtherApps:", 1);
}

static char *vytra_pick(int what, char *kinds, const char *name) {
    void *pool = cocoa.objc_autoreleasePoolPush();
    void *panel = what == 1 ? cocoa_ask(CLASS("NSSavePanel"), "savePanel")
                            : cocoa_ask(CLASS("NSOpenPanel"), "openPanel");
    cocoa_set(panel, "setCanCreateDirectories:", 1);
    if (what == 1) {
        cocoa_give(panel, "setNameFieldStringValue:", cocoa_text(name));
    } else {
        cocoa_set(panel, "setCanChooseFiles:", what == 0);
        cocoa_set(panel, "setCanChooseDirectories:", what == 2);
    }
    if (*kinds != 0) {
        cocoa_give(panel, "setAllowedFileTypes:",
                   SEND(void *, (void *, void *, void *), cocoa_text(kinds),
                        "componentsSeparatedByString:", cocoa_text(";")));
    }
    char *result = NULL;
    if ((long)(intptr_t)cocoa_ask(panel, "runModal") == 1) {
        const char *path = cocoa_ask(cocoa_ask(cocoa_ask(panel, "URL"), "path"), "UTF8String");
        result = path == NULL ? NULL : strdup(path);
    }
    /* The keys do not come back to the window by themselves. */
    cocoa_give(panel, "orderOut:", NULL);
    cocoa_give(cocoa.window, "makeKeyAndOrderFront:", NULL);
    cocoa.objc_autoreleasePoolPop(pool);
    return result;
}

static void vytra_end(void) {
    if (cocoa.window != NULL) {
        cocoa_give(cocoa.window, "setDelegate:", NULL);
        (void)cocoa_ask(cocoa.window, "close");
    }
    if (cocoa.view != NULL) {
        cocoa_give(cocoa.view, "setNavigationDelegate:", NULL);
        cocoa_give(cocoa_ask(cocoa_ask(cocoa.view, "configuration"), "userContentController"),
                   "removeScriptMessageHandlerForName:", cocoa_text("isimud"));
        (void)cocoa_ask(cocoa.view, "release");
        cocoa.view = NULL;
    }
    if (cocoa.window != NULL) {
        (void)cocoa_ask(cocoa.window, "release");
        cocoa.window = NULL;
        /* What is left to do for it. */
        while (vytra_event("distantPast")) {
        }
    }
}
#else
void isimud_rt_vytra_open(IsimudString *title, int64_t width, int64_t height, IsimudString *theme,
                         IsimudString *icon, _Bool has_glass) {
    (void)width;
    (void)height;
    (void)has_glass;
    isimud_rt_string_release(title);
    isimud_rt_string_release(theme);
    isimud_rt_string_release(icon);
    failure = text_of("`std.vytra` opens windows only on Linux, Windows and macOS");
}

void isimud_rt_vytra_show(IsimudString *tree) { isimud_rt_string_release(tree); }

int64_t isimud_rt_vytra_wait(void) { return -1; }

IsimudString *isimud_rt_vytra_written(void) { return text_of(""); }

void isimud_rt_vytra_close(void) {}

void isimud_rt_vytra_refresh(void) {}

void isimud_rt_vytra_answer(IsimudString *path) { isimud_rt_string_release(path); }

IsimudString *isimud_rt_vytra_pick(int64_t what, IsimudString *kinds, IsimudString *name) {
    (void)what;
    isimud_rt_string_release(kinds);
    isimud_rt_string_release(name);
    failure = text_of("there is no window to choose a file in");
    return NULL;
}
#endif

/* Returns the exit status of a program whose `main` returned. Output that
 * could not be written, for example to a full disk, is a failure. */
/* Which test to run: the last argument, which the program does not see. */
int64_t isimud_rt_test_number(void) {
    if (argument_count < 2) {
        return -1;
    }
    argument_count--;
#ifdef _WIN32
    return wcstoll(arguments[argument_count], NULL, 10);
#else
    return strtoll(arguments[argument_count], NULL, 10);
#endif
}

int32_t isimud_rt_finish(void) {
    /* What a `drop` makes can lead back to itself too. */
    while (collect()) {
    }
#ifdef ISIMUD_RT_CHECK_LEAKS
    fprintf(stderr, "objects still in use: %" PRId64 "\n", objects_in_use);
#endif
    if (at_finish != NULL) {
        fflush(stdout);
        at_finish();
    }
    if (fflush(stdout) != 0 || ferror(stdout)) {
        fputs("error: could not write to standard output\n", stderr);
        return 1;
    }
    return 0;
}
