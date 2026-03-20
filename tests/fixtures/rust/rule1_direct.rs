fn fibonacci(n: u32) -> u32 {
    assert!(n < 100);
    assert!(n > 0);
    if n <= 1 {
        return n;
    }
    fibonacci(n - 1) + fibonacci(n - 2)
}
