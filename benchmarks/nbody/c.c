#include <math.h>
#include <stdio.h>
struct body { double x, y, z, vx, vy, vz, mass; };
static struct body bodies[] = {
    {0, 0, 0, 0, 0, 0, 40.0},
    {4.8, -1.1, -0.1, 0.6, 2.8, -0.02, 0.04},
    {8.3, 4.1, -0.4, -1.0, 1.8, 0.008, 0.01},
    {12.8, -15.1, -0.2, 1.0, 0.8, -0.01, 0.002},
    {15.3, -25.9, 0.1, 0.9, 0.5, -0.03, 0.002},
};
static void advance(double step) {
    for (int i = 0; i < 5; i++) {
        for (int j = i + 1; j < 5; j++) {
            struct body *a = &bodies[i], *b = &bodies[j];
            double dx = a->x - b->x, dy = a->y - b->y, dz = a->z - b->z;
            double square = dx * dx + dy * dy + dz * dz;
            double force = step / (square * sqrt(square));
            a->vx -= dx * b->mass * force; a->vy -= dy * b->mass * force; a->vz -= dz * b->mass * force;
            b->vx += dx * a->mass * force; b->vy += dy * a->mass * force; b->vz += dz * a->mass * force;
        }
    }
    for (int i = 0; i < 5; i++) {
        struct body *a = &bodies[i];
        a->x += step * a->vx; a->y += step * a->vy; a->z += step * a->vz;
    }
}
int main(void) {
    for (int n = 0; n < 500000; n++) advance(0.01);
    printf("%lld\n", (long long)(bodies[1].x * 1000000));
}
