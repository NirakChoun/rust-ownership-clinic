use rust_ownership_clinic::cases::moves::append_after_move;

#[test]
fn case_01_appends_suffix_after_ownership_transfer() {
    let original = String::from("Rust");
    let result = append_after_move(original, " clinic");
    assert_eq!(result, "Rust clinic");
}

#[test]
fn case_01_borrows_suffix_without_consuming_it() {
    let suffix = String::from(" Rust");
    let result = append_after_move(String::new(), &suffix);
    assert_eq!(result, " Rust");
    assert_eq!(suffix, " Rust");
}
