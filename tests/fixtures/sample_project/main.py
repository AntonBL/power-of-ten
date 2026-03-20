def recursive_sum(n):
    if n <= 0:
        return 0
    return n + recursive_sum(n - 1)

def server():
    while True:
        handle_request()
