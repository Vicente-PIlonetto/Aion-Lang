counts = {}
seed = 42
for _ in range(1000000):
    seed = (seed * 1103515245 + 12345) % 2147483648
    key = seed % 200000
    if key in counts:
        counts[key] += 1
    else:
        counts[key] = 1
print(len(counts), max(counts.values()))
