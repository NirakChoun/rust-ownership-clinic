/// Appends two borrowed suffixes sequentially.
///
/// ```compile_fail,E0499
/// let mut value = String::from("Rust");
/// let first = &mut value;
/// let second = &mut value;
/// first.push_str(" ownership");
/// second.push_str(" clinic");
/// ```
///
/// ```
/// use rust_ownership_clinic::cases::borrows::append_two;
///
/// let mut value = String::from("Rust");
/// append_two(&mut value, " ownership", " clinic");
/// assert_eq!(value, "Rust ownership clinic");
/// ```
pub fn append_two(value: &mut String, first: &str, second: &str) {
    value.push_str(first);
    value.push_str(second);
}

/// Returns the original byte length before appending the suffix.
///
/// ```compile_fail,E0502
/// let mut value = String::from("Rust");
/// let view = value.as_str();
/// value.push_str(" clinic");
/// println!("{}", view.len());
/// ```
///
/// ```
/// use rust_ownership_clinic::cases::borrows::length_before_append;
///
/// let mut value = String::from("Rust");
/// let before = length_before_append(&mut value, " clinic");
/// assert_eq!(before, 4);
/// assert_eq!(value, "Rust clinic");
/// ```
pub fn length_before_append(value: &mut String, suffix: &str) -> usize {
    let view = value.as_str();
    let before = view.len();
    value.push_str(suffix);
    before
}

#[cfg(test)]
mod tests {
    use super::{append_two, length_before_append};

    #[test]
    fn empty_suffixes_preserve_contents() {
        let mut value = String::from("Rust");
        append_two(&mut value, "", "");
        assert_eq!(value, "Rust");
    }

    #[test]
    fn length_counts_utf8_bytes() {
        let mut value = String::from("\u{e9}");
        assert_eq!(length_before_append(&mut value, "!"), 2);
        assert_eq!(value, "\u{e9}!");
    }
}
