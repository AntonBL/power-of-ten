def process(data):
    x = data.strip()
    y = x.lower()
    z = y.replace("a", "b")
    w = z.split(",")
    return w
