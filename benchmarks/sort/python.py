def sift(items, start, end):
    root = start
    while 2 * root + 1 < end:
        child = 2 * root + 1
        if child + 1 < end and items[child] < items[child + 1]:
            child += 1
        if items[root] >= items[child]:
            break
        items[root], items[child] = items[child], items[root]
        root = child


count = 500000
seed = 42
items = []
for _ in range(count):
    seed = (seed * 1103515245 + 12345) % 2147483648
    items.append(seed)
for start in range(count // 2 - 1, -1, -1):
    sift(items, start, count)
for end in range(count - 1, 0, -1):
    items[0], items[end] = items[end], items[0]
    sift(items, 0, end)
print(items[0], items[250000], items[499999])
