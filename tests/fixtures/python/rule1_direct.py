def factorial(n):
    assert isinstance(n, int)
    assert n >= 0
    if n <= 1:
        return 1
    return n * factorial(n - 1)
