#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
static void sift(int64_t *items, int64_t start, int64_t end) {
    int64_t root = start;
    while (2 * root + 1 < end) {
        int64_t child = 2 * root + 1;
        if (child + 1 < end && items[child] < items[child + 1]) child++;
        if (items[root] >= items[child]) break;
        int64_t held = items[root];
        items[root] = items[child];
        items[child] = held;
        root = child;
    }
}
int main(void) {
    int64_t count = 500000, seed = 42, *items = malloc((size_t)count * sizeof *items);
    for (int64_t i = 0; i < count; i++) items[i] = seed = (seed * 1103515245 + 12345) % 2147483648;
    for (int64_t start = count / 2 - 1; start >= 0; start--) sift(items, start, count);
    for (int64_t end = count - 1; end > 0; end--) {
        int64_t held = items[0];
        items[0] = items[end];
        items[end] = held;
        sift(items, 0, end);
    }
    printf("%lld %lld %lld\n", (long long)items[0], (long long)items[250000], (long long)items[499999]);
    free(items);
}
