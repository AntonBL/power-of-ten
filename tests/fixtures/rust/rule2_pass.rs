fn process(items: &[i32]) {
    assert!(!items.is_empty());
    assert!(items.len() < 1000);
    for item in items {
        handle(item);
    }
}
