use crate::ratio::Sign;

/// Negative when the first text comes before the second, positive when it comes after, zero when
/// they are the same: the order of their UTF-16 code units, the order JavaScript's `<` gives to
/// two strings, so that an adapter orders texts as the interface does. It rests on nothing a
/// machine sets. A character beyond U+FFFF, written as two surrogates from U+D800, comes before
/// one from U+E000 to U+FFFF, where the order of code points puts it after.
pub fn compare_texts(first: &str, second: &str) -> Sign {
    first.encode_utf16().cmp(second.encode_utf16()).into()
}
