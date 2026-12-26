//! `Number(string)`, `Math.round` and `Math.max`.

use lazy_regex::regex;

/// `Number(text)`: NaN for what is not a number, 0 for an empty text.
pub fn parse_number(text: &str) -> f64 {
    let text = super::trim(text);
    match text {
        "" => return 0.0,
        "Infinity" | "+Infinity" => return f64::INFINITY,
        "-Infinity" => return f64::NEG_INFINITY,
        _ => {}
    }
    for (prefix, radix) in [("0x", 16), ("0o", 8), ("0b", 2)] {
        if let Some(digits) = text.strip_prefix(prefix).or_else(|| text.strip_prefix(&prefix.to_uppercase())) {
            let value = digits.chars().try_fold(0.0, |sum, c| Some(sum * f64::from(radix) + f64::from(c.to_digit(radix)?)));
            return value.filter(|_| !digits.is_empty()).unwrap_or(f64::NAN);
        }
    }
    // Rust would also accept "inf" and "nan", which JavaScript does not.
    if !regex!(r"^[+-]?(?:[0-9]+(?:\.[0-9]*)?|\.[0-9]+)(?:[eE][+-]?[0-9]+)?$").is_match(text) {
        return f64::NAN;
    }
    text.parse().unwrap_or(f64::NAN)
}

/// `Math.round`: halves go towards +infinity (-2.5 gives -2), unlike `f64::round`.
pub fn round(n: f64) -> f64 {
    let floor = n.floor();
    if n - floor >= 0.5 {
        floor + 1.0
    } else {
        floor
    }
}

/// `Math.max` of two numbers: NaN wins, unlike `f64::max`.
pub fn max(a: f64, b: f64) -> f64 {
    if a.is_nan() || b.is_nan() {
        f64::NAN
    } else {
        a.max(b)
    }
}
