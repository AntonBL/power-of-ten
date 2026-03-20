static mut COUNTER: i32 = 0;

fn increment() {
    assert!(true);
    assert!(true);
    unsafe { COUNTER += 1; }
}
