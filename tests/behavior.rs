use rust_ownership_clinic::cases::borrows::{append_two, length_before_append};
use rust_ownership_clinic::cases::lifetimes::{longer, owned_message};
use rust_ownership_clinic::cases::moves::append_after_move;
use rust_ownership_clinic::cases::strings::byte_length;
use rust_ownership_clinic::cases::vectors::{first_text, push_and_first};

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

#[test]
fn case_04_returns_an_owner_that_survives_the_call() {
    let message = owned_message();
    assert_eq!(message, "Rust clinic");
    let moved = message;
    assert_eq!(moved, "Rust clinic");
}

#[test]
fn case_08_selects_either_input_without_consuming_it() {
    let left = String::from("Rust");
    let right = String::from("clinic");
    assert_eq!(longer(&left, &right), "clinic");
    assert_eq!(longer(&right, &left), "clinic");
    assert_eq!(left, "Rust");
    assert_eq!(right, "clinic");
}

#[test]
fn case_08_borrows_the_selected_input_storage() {
    let left = String::from("longer");
    let right = String::from("x");
    let selected = longer(&left, &right);
    assert!(std::ptr::eq(selected.as_ptr(), left.as_ptr()));
}

#[test]
fn case_05_borrows_an_owned_string_without_consuming_it() {
    let mut value = String::from("Rust");
    assert_eq!(byte_length(&value), 4);
    value.push('!');
    assert_eq!(value, "Rust!");
}

#[test]
fn case_06_borrows_element_storage_without_removing_it() {
    let values = vec![String::from("Rust"), String::from("clinic")];
    let first = first_text(&values);
    assert_eq!(first, Some("Rust"));
    assert!(std::ptr::eq(
        first.expect("nonempty vector").as_ptr(),
        values[0].as_ptr()
    ));
    assert_eq!(values, ["Rust", "clinic"]);
}

#[test]
fn case_07_borrows_after_capacity_growth() {
    let mut values = vec![String::from("Rust")];
    let old_capacity = values.capacity();
    values.resize_with(old_capacity, String::new);
    assert_eq!(push_and_first(&mut values, String::from("clinic")), "Rust");
    assert!(values.capacity() > old_capacity);
    assert_eq!(values.len(), old_capacity + 1);
    assert_eq!(values.last().map(String::as_str), Some("clinic"));
}

#[test]
fn case_07_push_into_empty_vector_returns_new_first_element() {
    let mut values = Vec::new();
    assert_eq!(push_and_first(&mut values, String::from("Rust")), "Rust");
    assert_eq!(values, ["Rust"]);
}
