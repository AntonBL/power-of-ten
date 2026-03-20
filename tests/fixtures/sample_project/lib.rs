fn fibonacci(n: u32) -> u32 {
    if n <= 1 { return n; }
    fibonacci(n - 1) + fibonacci(n - 2)
}

fn allocator() {
    let v = Vec::new();
    let s = String::from("hello");
    println!("{:?} {}", v, s);
}
