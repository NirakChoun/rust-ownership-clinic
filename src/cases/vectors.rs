//! Cases 06 and 07: ownership and borrowing within vectors.

/// Borrows the first string as a slice, or returns `None` for an empty slice.
///
/// ```compile_fail,E0507
/// let values = vec![String::from("Rust")];
/// let first = values[0];
/// println!("{first}");
/// ```
///
/// ```
/// use rust_ownership_clinic::cases::vectors::first_text;
///
/// let values = vec![String::from("Rust")];
/// assert_eq!(first_text(&values), Some("Rust"));
/// assert_eq!(values.len(), 1);
/// ```
pub fn first_text(values: &[String]) -> Option<&str> {
    values.first().map(String::as_str)
}

/// Appends an owned string, then borrows the first element.
///
/// The caller retains the vector; `value` moves into it. The returned view
/// borrows the vector after the push, which may have reallocated its storage.
///
/// ```compile_fail,E0502
/// let mut values = vec![String::from("Rust")];
/// let first = &values[0];
/// values.push(String::from("clinic"));
/// println!("{first}");
/// ```
///
/// ```
/// use rust_ownership_clinic::cases::vectors::push_and_first;
///
/// let mut values = vec![String::from("Rust")];
/// assert_eq!(push_and_first(&mut values, String::from("clinic")), "Rust");
/// assert_eq!(values.len(), 2);
/// ```
pub fn push_and_first(values: &mut Vec<String>, value: String) -> &str {
    values.push(value);
    // A successful push guarantees that index zero exists.
    values[0].as_str()
}

#[cfg(test)]
mod tests {
    use super::{first_text, push_and_first};

    #[test]
    fn empty_slice_has_no_first_element() {
        assert_eq!(first_text(&[]), None);
    }

    #[test]
    fn push_preserves_first_element_and_order() {
        let mut values = vec![String::from("a"), String::from("b")];
        assert_eq!(push_and_first(&mut values, String::from("c")), "a");
        assert_eq!(values, ["a", "b", "c"]);
    }
}
