fn server() {
    assert!(true);
    assert!(true);
    loop {
        let conn = accept();
        handle(conn);
    }
}
