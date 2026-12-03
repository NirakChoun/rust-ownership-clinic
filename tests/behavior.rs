use rust_ownership_clinic::cases::borrows::{append_two, length_before_append};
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

#[test]
fn case_02_appends_in_order_without_consuming_the_owner() {
    let mut value = String::from("Rust");
    let first = String::from(" ownership");
    let second = String::from(" clinic");
    append_two(&mut value, &first, &second);
    assert_eq!(value, "Rust ownership clinic");
    assert_eq!(first, " ownership");
    assert_eq!(second, " clinic");
    value.push('!');
    assert_eq!(value, "Rust ownership clinic!");
}

#[test]
fn case_03_returns_original_length_and_mutates_the_string() {
    let mut value = String::from("Rust");
    let before = length_before_append(&mut value, " clinic");
    assert_eq!(before, 4);
    assert_eq!(value, "Rust clinic");
}

#[test]
fn case_03_handles_an_empty_original_string() {
    let mut value = String::new();
    assert_eq!(length_before_append(&mut value, "Rust"), 0);
    assert_eq!(value, "Rust");
}
