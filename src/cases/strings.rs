//! Case 05: owned strings and borrowed string slices.

/// Returns the UTF-8 byte length without consuming the caller's string.
///
/// ```compile_fail,E0308
/// fn byte_length(value: &str) -> usize { value.len() }
/// let value = String::from("Rust");
/// println!("{}", byte_length(value));
/// ```
///
/// ```
/// use rust_ownership_clinic::cases::strings::byte_length;
///
/// let value = String::from("Rust");
/// assert_eq!(byte_length(&value), 4);
/// assert_eq!(value, "Rust");
/// ```
pub fn byte_length(value: &str) -> usize {
    value.len()
}

#[cfg(test)]
mod tests {
    use super::byte_length;

    #[test]
    fn counts_bytes_not_characters() {
        assert_eq!(byte_length(""), 0);
        assert_eq!(byte_length("\u{e9}"), 2);
    }
}
