//! `String(number)`. gamedata-builder (js/number.rs) writes numbers the same way; the engine
//! keeps its own copy because the app must not depend on the builder.

// The fewest digits that read back as `n`, as "d.ddde-7". `{:e}` finds how many; when two such
// texts are equally near, JavaScript takes the even one, which only rounding to that length does.
fn shortest(n: f64) -> String {
    let fewest = format!("{n:e}");
    let digits = fewest
        .split_once('e')
        .map_or(0, |(mantissa, _)| mantissa.len() - usize::from(mantissa.contains('.')));
    let rounded = format!("{n:.*e}", digits.saturating_sub(1));
    if rounded.parse() == Ok(n) {
        rounded
    } else {
        fewest
    }
}

/// `Number::toString`: what `JSON.stringify` and object keys write (5, not 5.0).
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
