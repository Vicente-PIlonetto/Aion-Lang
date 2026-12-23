def matrix(size, seed):
    return [[float((i * seed + j) % 100) for j in range(size)] for i in range(size)]


def multiply(a, b, size):
    result = []
    for i in range(size):
        row = []
        for j in range(size):
            total = 0.0
            for k in range(size):
                total += a[i][k] * b[k][j]
            row.append(total)
        result.append(row)
    return result


size = 200
print(int(sum(sum(row) for row in multiply(matrix(size, 3), matrix(size, 7), size))))
