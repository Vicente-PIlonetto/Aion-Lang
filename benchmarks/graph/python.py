count = 100000
seed = 42
edges = []
for node in range(count):
    ends = []
    for i in range(5):
        seed = (seed * 1103515245 + 12345) % 2147483648
        ends.append(seed % count)
    edges.append(ends)
total = 0
for start in range(10):
    distances = [-1] * count
    distances[start] = 0
    queue = [start]
    for node in queue:
        for end in edges[node]:
            if distances[end] < 0:
                distances[end] = distances[node] + 1
                queue.append(end)
    total += sum(distances)
print(total)
