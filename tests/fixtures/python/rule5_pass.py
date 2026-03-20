def validate_input(data):
    assert isinstance(data, dict), "data must be a dict"
    assert "key" in data, "data must contain 'key'"
    return data["key"]
