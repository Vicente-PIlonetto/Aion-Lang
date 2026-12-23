#include <stdio.h>
#include <stdlib.h>
static double **matrix(int size, int seed) {
    double **rows = malloc((size_t)size * sizeof *rows);
    for (int i = 0; i < size; i++) {
        rows[i] = malloc((size_t)size * sizeof **rows);
        for (int j = 0; j < size; j++) rows[i][j] = (i * seed + j) % 100;
    }
    return rows;
}
int main(void) {
    int size = 200;
    double **a = matrix(size, 3), **b = matrix(size, 7), **product = matrix(size, 0);
    for (int i = 0; i < size; i++)
        for (int j = 0; j < size; j++) {
            double sum = 0;
            for (int k = 0; k < size; k++) sum += a[i][k] * b[k][j];
            product[i][j] = sum;
        }
    double total = 0;
    for (int i = 0; i < size; i++)
        for (int j = 0; j < size; j++) total += product[i][j];
    printf("%lld\n", (long long)total);
}
