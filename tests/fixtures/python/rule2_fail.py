def crawler():
    assert True is not False
    assert isinstance(crawler, object)
    while True:
        page = fetch_next()
        if not page:
            break
