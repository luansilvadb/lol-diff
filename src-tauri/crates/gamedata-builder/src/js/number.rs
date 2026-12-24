//! `String(number)`, `Number(string)`, `Math.round` and `Math.max`.

use lazy_regex::regex;

// The fewest digits that read back as `n`, as "d.ddde-7". `{:e}` finds how many; when two such
// texts are equally near, JavaScript takes the even one, which only rounding to that length does.
fn shortest(n: f64) -> String {
    let fewest = format!("{n:e}");
    let digits = fewest.split_once('e').map_or(0, |(mantissa, _)| mantissa.len() - usize::from(mantissa.contains('.')));
    let rounded = format!("{n:.*e}", digits.saturating_sub(1));
    if rounded.parse() == Ok(n) {
        rounded
    } else {
        fewest
    }
}

/// `Number::toString`: what template strings and `JSON.stringify` write (5, not 5.0).
pub fn number_to_string(n: f64) -> String {
    if n.is_nan() {
        return "NaN".into();
    }
    if n == 0.0 {
        return "0".into();
    }
    let sign = if n < 0.0 { "-" } else { "" };
    if n.is_infinite() {
        return format!("{sign}Infinity");
    }
    let scientific = shortest(n.abs());
    let (mantissa, exponent) = scientific.split_once('e').unwrap_or((&scientific, "0"));
    let digits = mantissa.replace('.', "");
    let count = digits.len() as i32;
    // How many digits stand before the decimal point.
    let point = exponent.parse::<i32>().unwrap_or_default() + 1;
    let text = if count <= point && point <= 21 {
        format!("{digits}{}", "0".repeat((point - count) as usize))
    } else if 0 < point && point <= 21 {
        format!("{}.{}", &digits[..point as usize], &digits[point as usize..])
    } else if -6 < point && point <= 0 {
        format!("0.{}{digits}", "0".repeat(-point as usize))
    } else {
        let (first, rest) = digits.split_at(1);
        let dot = if rest.is_empty() { "" } else { "." };
        format!("{first}{dot}{rest}e{:+}", point - 1)
    };
    format!("{sign}{text}")
}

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
