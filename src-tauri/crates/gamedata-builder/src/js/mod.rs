//! The JavaScript behaviour the database depends on, where Rust does it differently.

mod json;
mod number;
mod object;

pub use gamedata::number_to_string;
pub use json::stringify;
pub use number::{max, parse_number, round};
pub use object::entries;

/// White space and line terminators as `\s` and `trim()` see them: Unicode's White_Space, but
/// without U+0085 and with U+FEFF. In a pattern the same set is `[\s\x{FEFF}--\x{85}]`.
pub fn is_space(c: char) -> bool {
    (c.is_whitespace() && c != '\u{85}') || c == '\u{FEFF}'
}

pub fn trim(text: &str) -> &str {
    text.trim_matches(is_space)
}

/// The order of a plain `Array.prototype.sort()` on strings: by UTF-16 code units.
pub fn utf16_order(a: &str, b: &str) -> std::cmp::Ordering {
    a.encode_utf16().cmp(b.encode_utf16())
}
