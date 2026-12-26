use sgcalc::calculator::evaluate;

#[test]
fn square_and_cube_roots_work() {
    assert!((evaluate("√64").unwrap() - 8.0).abs() < 1e-12);
    assert!((evaluate("2√64").unwrap() - 8.0).abs() < 1e-12);
    assert!((evaluate("3√27").unwrap() - 3.0).abs() < 1e-12);
    assert!((evaluate("3√-27").unwrap() + 3.0).abs() < 1e-12);
}

#[test]
fn nth_root_supports_negative_odd_roots() {
    assert!((evaluate("5√32").unwrap() - 2.0).abs() < 1e-12);
    assert!((evaluate("3√(-27)").unwrap() + 3.0).abs() < 1e-12);
}

#[test]
fn nth_root_rejects_negative_even_root() {
    assert!(evaluate("4√-16").is_err());
}
