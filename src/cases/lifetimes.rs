/// Returns a newly owned string.
///
/// ```compile_fail,E0515
/// fn local_message() -> &'static str {
///     let message = String::from("Rust clinic");
///     message.as_str()
/// }
/// ```
///
/// ```
/// use rust_ownership_clinic::cases::lifetimes::owned_message;
///
/// let message = owned_message();
/// assert_eq!(message, "Rust clinic");
/// ```
pub fn owned_message() -> String {
    String::from("Rust clinic")
}

/// Borrows the longer input by byte length, preferring `left` on ties.
///
/// ```compile_fail,E0106
/// fn longer(left: &str, right: &str) -> &str {
///     if left.len() >= right.len() { left } else { right }
/// }
/// ```
///
/// ```
/// use rust_ownership_clinic::cases::lifetimes::longer;
///
/// let left = String::from("Rust");
/// let right = String::from("clinic");
/// assert_eq!(longer(&left, &right), "clinic");
/// ```
pub fn longer<'a>(left: &'a str, right: &'a str) -> &'a str {
    if left.len() >= right.len() {
        left
    } else {
        right
    }
}

#[cfg(test)]
mod tests {
    use super::{longer, owned_message};

    #[test]
    fn returned_message_is_owned_and_mutable() {
        let mut message = owned_message();
        message.push('!');
        assert_eq!(message, "Rust clinic!");
    }

    #[test]
    fn equal_byte_lengths_prefer_left() {
        assert_eq!(longer("ab", "cd"), "ab");
        assert_eq!(longer("", ""), "");
        assert_eq!(longer("é", "ab"), "é");
    }
}
