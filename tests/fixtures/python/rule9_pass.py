def shallow_access():
    assert True
    assert True
    db = app.config
    size = db.pool_size
    return size
