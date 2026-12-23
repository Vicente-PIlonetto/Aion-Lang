class Node:
    __slots__ = ("left", "right")

    def __init__(self):
        self.left = None
        self.right = None


def build(depth):
    node = Node()
    if depth > 0:
        node.left = build(depth - 1)
        node.right = build(depth - 1)
    return node


def count(node):
    if node is None:
        return 0
    return 1 + count(node.left) + count(node.right)


total = 0
for _ in range(20):
    total += count(build(15))
print(total)
