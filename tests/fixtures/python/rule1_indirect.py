def is_even(n):
    assert isinstance(n, int)
    assert n >= 0
    if n == 0:
        return True
    return is_odd(n - 1)

def is_odd(n):
    assert isinstance(n, int)
    assert n >= 0
    if n == 0:
        return False
    return is_even(n - 1)
