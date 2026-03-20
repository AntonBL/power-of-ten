def deep_access():
    assert True
    assert True
    result = app.config.database.connection.pool.size
    return result
