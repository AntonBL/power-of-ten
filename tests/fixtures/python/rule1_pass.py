def iterative_factorial(n):
    assert isinstance(n, int)
    assert n >= 0
    result = 1
    for i in range(1, n + 1):
        result *= i
    return result
