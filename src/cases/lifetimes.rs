//! Corrected examples of lifetime validity and explicit lifetime relationships.

/// Returns a newly constructed string by transferring ownership to the caller.
///
/// A reference cannot escape a function when its referent is a local owner.
/// Even an explicit `'static` return type cannot extend the owner's lifetime.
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

/// Returns the longer input by UTF-8 byte length, preferring `left` on ties.
///
/// The result borrows from one of the inputs. Both inputs must be valid for
/// the lifetime `'a` used by the result; neither is consumed or copied.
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
