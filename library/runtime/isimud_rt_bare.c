/* The Isimud runtime for programs without an operating system. The driver embeds this file
 * and compiles it into them instead of `isimud_rt.c`. It must not need the C library. */

/* Before LLVM 18, `i128` was placed at multiples of 8 bytes on x86-64, and C places it at multiples
 * of 16, so both would look for the parts of a struct in different places. The versions of Apple
 * count in another way, and its processors have the same rule in all. */
#if defined(__x86_64__) && !defined(__apple_build_version__) && __clang_major__ < 18
#error "Isimud needs clang 18 or newer"
#endif

#include <stddef.h>
#include <stdint.h>

/* No stack is below it, so nothing is ever over. The program knows where its stack is. */
char *isimud_rt_stack_limit = NULL;

/* The program may define it. Afterwards the processor stops. */
__attribute__((weak)) void isimud_panic(const uint8_t *message, int64_t length) {
    (void)message;
    (void)length;
}

_Noreturn void isimud_rt_panic(const char *message, int64_t length) {
    /* A panic while handling one must not go on forever. */
    static volatile _Bool is_panicking;
    if (!is_panicking) {
        is_panicking = 1;
        isimud_panic((const uint8_t *)message, length);
    }
    for (;;) {
#if defined(__x86_64__)
        __asm__ volatile("cli; hlt");
#elif defined(__aarch64__)
        __asm__ volatile("msr daifset, #15; wfi");
#endif
    }
}

/* The compiler calls these four for values that take much room. The empty instructions
 * keep it from turning a loop into a call of the function it is in. */

__attribute__((weak)) void *memcpy(void *restrict to, const void *restrict from, size_t size) {
    unsigned char *out = to;
    const unsigned char *in = from;
    for (size_t i = 0; i < size; i++) {
        out[i] = in[i];
        __asm__ volatile("");
    }
    return to;
}

__attribute__((weak)) void *memmove(void *to, const void *from, size_t size) {
    unsigned char *out = to;
    const unsigned char *in = from;
    if ((uintptr_t)to <= (uintptr_t)from) {
        return memcpy(to, from, size);
    }
    while (size-- > 0) {
        out[size] = in[size];
        __asm__ volatile("");
    }
    return to;
}

__attribute__((weak)) void *memset(void *to, int value, size_t size) {
    unsigned char *out = to;
    for (size_t i = 0; i < size; i++) {
        out[i] = (unsigned char)value;
        __asm__ volatile("");
    }
    return to;
}

__attribute__((weak)) int memcmp(const void *left, const void *right, size_t size) {
    const unsigned char *a = left;
    const unsigned char *b = right;
    for (size_t i = 0; i < size; i++) {
        if (a[i] != b[i]) {
            return a[i] < b[i] ? -1 : 1;
        }
        __asm__ volatile("");
    }
    return 0;
}

void isimud_rt_memory_copy(void *to, const void *from, int64_t size) {
    memmove(to, from, (size_t)size);
}

/* `defer` is made for errors too, which these programs do not have. */

void *isimud_rt_take_error(void) {
    return NULL;
}

void isimud_rt_list_retain(void *list) {
    (void)list;
}

void isimud_rt_list_release(void *list) {
    (void)list;
}
