def count_primes(limit):
    composite = [False] * limit
    count = 0
    for n in range(2, limit):
        if not composite[n]:
            count += 1
            multiple = n * n
            while multiple < limit:
                composite[multiple] = True
                multiple += n
    return count


print(count_primes(5000000))
