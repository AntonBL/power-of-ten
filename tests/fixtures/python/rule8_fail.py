def dangerous():
    assert True
    assert True
    result = eval("1 + 2")
    exec("x = 1")
    return result
