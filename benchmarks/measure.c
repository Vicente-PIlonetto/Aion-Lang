/* Runs a program and writes to a file how long it took, in seconds, how long processors worked for
 * it, and the most memory it had, in KiB. It is this small because a program starts with the
 * memory of who starts it, and the system counts that too. */

#include <stdio.h>
#include <sys/resource.h>
#include <sys/wait.h>
#include <time.h>
#include <unistd.h>

static double seconds(struct timeval time) {
    return (double)time.tv_sec + (double)time.tv_usec / 1e6;
}

int main(int count, char **args) {
    if (count < 3) {
        return 2;
    }
    struct timespec start, end;
    clock_gettime(CLOCK_MONOTONIC, &start);
    pid_t program = fork();
    if (program == 0) {
        execvp(args[2], args + 2);
        _exit(127);
    }
    int status;
    struct rusage used;
    if (program < 0 || wait4(program, &status, 0, &used) < 0) {
        return 1;
    }
    clock_gettime(CLOCK_MONOTONIC, &end);
    double whole = (double)(end.tv_sec - start.tv_sec) + (double)(end.tv_nsec - start.tv_nsec) / 1e9;
#ifdef __APPLE__
    used.ru_maxrss /= 1024;
#endif
    FILE *out = fopen(args[1], "w");
    if (out == NULL) {
        return 1;
    }
    fprintf(out, "%f %f %ld\n", whole, seconds(used.ru_utime) + seconds(used.ru_stime), used.ru_maxrss);
    fclose(out);
    return WIFEXITED(status) ? WEXITSTATUS(status) : 128 + WTERMSIG(status);
}
