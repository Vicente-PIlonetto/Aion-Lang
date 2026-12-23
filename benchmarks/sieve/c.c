#include <stdbool.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
static int64_t count_primes(int64_t limit) {
    bool *composite = calloc((size_t)limit, sizeof *composite);
    int64_t count = 0;
    for (int64_t n = 2; n < limit; n++) {
        if (!composite[n]) {
            count++;
            for (int64_t multiple = n * n; multiple < limit; multiple += n) composite[multiple] = true;
        }
    }
    free(composite);
    return count;
}
int main(void) { printf("%lld\n", (long long)count_primes(5000000)); }
