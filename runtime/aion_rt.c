/* The AION v0.1 runtime for hosted targets. The driver embeds this file and
 * compiles it into every executable. Its functions are declared in
 * crates/aion-codegen/src/llvm.rs; keep the two in step. */

#include <inttypes.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>

void aion_rt_print_int(int64_t value) {
    printf("%" PRId64 "\n", value);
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
