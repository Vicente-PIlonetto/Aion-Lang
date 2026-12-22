/* The AION v0.1 runtime for hosted targets. The driver embeds this file and
 * compiles it into every executable. Its functions are declared in
 * crates/aion-codegen/src/llvm.rs; keep the two in step. */

#include <inttypes.h>
#include <math.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>

void aion_rt_print_int(int64_t value) {
    printf("%" PRId64 "\n", value);
}

void aion_rt_print_uint(uint64_t value) {
    printf("%" PRIu64 "\n", value);
}

/* Prints the shortest decimal that reads back as the same value. */
void aion_rt_print_float(double value) {
    if (isnan(value)) {
        puts("nan");
        return;
    }
    if (isinf(value)) {
        puts(value < 0 ? "-inf" : "inf");
        return;
    }

    /* "-d.dddde-ddd": 17 digits always suffice for a double. */
    char text[32];
    int precision = 0;
    do {
        snprintf(text, sizeof text, "%.*e", precision, value);
    } while (strtod(text, NULL) != value && ++precision < 17);

    char digits[18];
    int count = 0;
    const char *cursor = text;
    if (*cursor == '-') {
        putchar('-');
        cursor++;
    }
    for (; *cursor != 'e'; cursor++) {
        if (*cursor >= '0' && *cursor <= '9') {
            digits[count++] = *cursor;
        }
    }
    int exponent = atoi(cursor + 1);

    if (exponent < -5 || exponent > 15) {
        putchar(digits[0]);
        if (count > 1) {
            printf(".%.*s", count - 1, digits + 1);
        }
        printf("e%d\n", exponent);
        return;
    }
    if (exponent < 0) {
        fputs("0.", stdout);
        for (int i = -1; i > exponent; i--) {
            putchar('0');
        }
        printf("%.*s\n", count, digits);
        return;
    }
    for (int i = 0; i <= exponent || i < count; i++) {
        if (i == exponent + 1) {
            putchar('.');
        }
        putchar(i < count ? digits[i] : '0');
    }
    puts(count <= exponent + 1 ? ".0" : "");
}

void aion_rt_print_bool(int32_t value) {
    puts(value ? "true" : "false");
}

/* Strings carry their length and may contain NUL bytes. */
void aion_rt_print_string(const char *text, int64_t length) {
    fwrite(text, 1, (size_t)length, stdout);
    putchar('\n');
}

_Noreturn void aion_rt_panic(const char *message, int64_t length) {
    fflush(stdout);
    fputs("panic: ", stderr);
    fwrite(message, 1, (size_t)length, stderr);
    fputc('\n', stderr);
    /* Panics do not unwind and run no cleanup. */
    _Exit(101);
}

/* Returns the exit status of a program whose `main` returned. Output that
 * could not be written, for example to a full disk, is a failure. */
int32_t aion_rt_finish(void) {
    if (fflush(stdout) != 0 || ferror(stdout)) {
        fputs("error: could not write to standard output\n", stderr);
        return 1;
    }
    return 0;
}
