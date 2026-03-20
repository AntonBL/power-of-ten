fn validate(x: i32, y: i32) {
    assert!(x > 0);
    assert_eq!(y, 42);
    let result = x + y;
    println!("{}", result);
}
