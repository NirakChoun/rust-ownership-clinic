//! Case 01: ownership transfer and use after move.

/// Transfers ownership of a string to a new binding, appends a borrowed
/// suffix, and returns the updated string by value.
///
/// The caller gives up ownership of `value`; `suffix` is only borrowed.
/// No clone is needed. Appending may grow the string's allocation.
///
/// # Invalid example
///
/// A moved `String` cannot be used through its previous binding.
///
/// ```compile_fail,E0382
/// let original = String::from("Rust");
/// let mut owner = original;
/// owner.push_str(" clinic");
/// println!("{original}");
/// ```
///
/// # Corrected example
///
/// ```
/// use rust_ownership_clinic::cases::moves::append_after_move;
///
/// let result = append_after_move(String::from("Rust"), " clinic");
/// assert_eq!(result, "Rust clinic");
/// ```
pub fn append_after_move(value: String, suffix: &str) -> String {
    let mut owner = value;
    owner.push_str(suffix);
    owner
}

#[cfg(test)]
mod tests {
    use super::append_after_move;

    #[test]
    fn empty_suffix_preserves_contents() {
        assert_eq!(append_after_move(String::from("Rust"), ""), "Rust");
    }
}
