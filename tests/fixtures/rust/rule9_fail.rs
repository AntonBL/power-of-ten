fn dangerous() {
    assert!(true);
    assert!(true);
    unsafe {
        let ptr = std::ptr::null::<i32>();
        let _ = *ptr;
    }
}
