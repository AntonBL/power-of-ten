use pot_core::language::Language;
use pot_parser::parse;

#[test]
fn parse_python_function() {
    let source = r#"
def hello(name):
    print(name)
"#;
    let result = parse(source, Language::Python).unwrap();
    assert_eq!(result.functions.len(), 1);
    assert_eq!(result.functions[0].name.as_deref(), Some("hello"));
}

#[test]
fn parse_python_with_assertions() {
    let source = r#"
def validate(data):
    assert isinstance(data, dict)
    assert "key" in data
    return data["key"]
"#;
    let result = parse(source, Language::Python).unwrap();
    assert_eq!(result.functions.len(), 1);
    assert_eq!(result.functions[0].assertions.len(), 2);
}

#[test]
fn parse_python_while_true() {
    let source = r#"
def server():
    while True:
        handle()
"#;
    let result = parse(source, Language::Python).unwrap();
    assert_eq!(result.functions[0].loops.len(), 1);
    assert!(!result.functions[0].loops[0].has_bounded_condition);
}

#[test]
fn parse_python_for_loop_is_bounded() {
    let source = r#"
def process():
    for i in range(10):
        handle(i)
"#;
    let result = parse(source, Language::Python).unwrap();
    assert_eq!(result.functions[0].loops.len(), 1);
    assert!(result.functions[0].loops[0].has_bounded_condition);
}

#[test]
fn parse_python_calls() {
    let source = r#"
def foo():
    bar()
    self.baz()
"#;
    let result = parse(source, Language::Python).unwrap();
    let calls = &result.functions[0].calls;
    assert_eq!(calls.len(), 2);
    assert_eq!(calls[0].callee, "bar");
    assert!(!calls[0].is_method_call);
    assert!(calls[1].is_method_call);
}

#[test]
fn parse_rust_function() {
    let source = r#"
fn hello(name: &str) {
    println!("{}", name);
}
"#;
    let result = parse(source, Language::Rust).unwrap();
    assert_eq!(result.functions.len(), 1);
    assert_eq!(result.functions[0].name.as_deref(), Some("hello"));
}

#[test]
fn parse_rust_assert_macros() {
    let source = r#"
fn validate(x: i32) {
    assert!(x > 0);
    assert_eq!(x, 42);
}
"#;
    let result = parse(source, Language::Rust).unwrap();
    assert!(
        result.functions[0].assertions.len() >= 2,
        "Expected at least 2 assertions, got {}",
        result.functions[0].assertions.len()
    );
}

#[test]
fn parse_rust_loop_unbounded() {
    let source = r#"
fn server() {
    loop {
        handle();
    }
}
"#;
    let result = parse(source, Language::Rust).unwrap();
    assert_eq!(result.functions[0].loops.len(), 1);
    assert!(!result.functions[0].loops[0].has_bounded_condition);
}

#[test]
fn parse_typescript_function() {
    let source = r#"
function hello(name: string) {
    console.log(name);
}
"#;
    let result = parse(source, Language::TypeScript).unwrap();
    assert_eq!(result.functions.len(), 1);
    assert_eq!(result.functions[0].name.as_deref(), Some("hello"));
}

#[test]
fn parse_typescript_arrow_function() {
    let source = r#"
const greet = (name: string) => {
    console.log(name);
};
"#;
    let result = parse(source, Language::TypeScript).unwrap();
    // Arrow functions may or may not have a "name" depending on tree-sitter
    assert_eq!(result.functions.len(), 1);
}
