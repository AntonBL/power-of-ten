def crawler(max_pages=100):
    assert max_pages > 0
    assert isinstance(max_pages, int)
    for i in range(max_pages):
        page = fetch_next()
        if not page:
            break
