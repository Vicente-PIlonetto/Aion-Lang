#include <stdio.h>
#include <stdlib.h>
struct node { struct node *left, *right; };
static struct node *build(int depth) {
    struct node *node = calloc(1, sizeof *node);
    if (depth > 0) {
        node->left = build(depth - 1);
        node->right = build(depth - 1);
    }
    return node;
}
static long count(const struct node *node) { return node ? 1 + count(node->left) + count(node->right) : 0; }
static void drop(struct node *node) {
    if (!node) return;
    drop(node->left);
    drop(node->right);
    free(node);
}
int main(void) {
    long total = 0;
    for (int round = 0; round < 20; round++) {
        struct node *tree = build(15);
        total += count(tree);
        drop(tree);
    }
    printf("%ld\n", total);
}
