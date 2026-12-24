//! The JavaScript behaviour reproduced, against what JavaScript itself answers.

use std::time::{Duration, UNIX_EPOCH};

use gamedata::OrderedMap;
use gamedata_builder::js::{entries, max, number_to_string, parse_number, round, stringify, utf16_order};
use gamedata_builder::time::iso_millis;

#[test]
fn numbers_are_written_as_javascript_writes_them() {
    let cases = [
        (5.0, "5"),
        (5.5, "5.5"),
        (-0.0, "0"),
        (1e21, "1e+21"),
        (1e20, "100000000000000000000"),
        (1e-7, "1e-7"),
        (0.000001, "0.000001"),
        (0.1 + 0.2, "0.30000000000000004"),
        (-1234.5678, "-1234.5678"),
        (100.0, "100"),
        (9007199254740992.0, "9007199254740992"),
        (1.5e300, "1.5e+300"),
        (5e-324, "5e-324"),
        // 271118887961778.125, halfway between two shortest texts: the even one.
        (f64::from_bits(0x42ee_d299_2048_9644), "271118887961778.12"),
        (f64::NAN, "NaN"),
        (f64::NEG_INFINITY, "-Infinity"),
    ];
    for (number, expected) in cases {
        assert_eq!(number_to_string(number), expected);
    }
    assert_eq!(stringify(&(5.0_f64, 2.5_f64, f64::NAN, f64::INFINITY, 7_u32)).unwrap(), "[5,2.5,null,null,7]");
}

#[test]
fn texts_are_read_as_numbers_as_javascript_reads_them() {
    let cases = [
        ("", 0.0),
        (" ", 0.0),
        ("5.", 5.0),
        (".5", 0.5),
        ("0x1A", 26.0),
        ("1e3", 1000.0),
        ("\u{A0}7\u{FEFF}", 7.0),
        ("-Infinity", f64::NEG_INFINITY),
    ];
    for (text, expected) in cases {
        assert_eq!(parse_number(text), expected, "{text:?}");
    }
    for text in ["inf", "nan", "1.2.3", ".", "0x", "+0x1", "1_000", "5\u{85}"] {
        assert!(parse_number(text).is_nan(), "{text:?}");
    }
}

#[test]
fn halves_round_up_and_nan_wins_a_maximum() {
    let cases = [(2.5, 3.0), (-2.5, -2.0), (-0.5, 0.0), (0.49999999999999994, 0.0), (1.005 * 100.0, 100.0), (-2.6, -3.0)];
    for (number, expected) in cases {
        assert_eq!(round(number), expected, "{number}");
    }
    assert!(max(1.0, f64::NAN).is_nan() && max(f64::NAN, 1.0).is_nan());
    assert_eq!(max(1.0, 2.0), 2.0);
}

#[test]
fn integer_keys_come_first_in_numeric_order_and_strings_sort_by_utf16() {
    let map: OrderedMap<u8> = ["b", "10", "2", "a", "02"].iter().map(|key| (key.to_string(), 0)).collect();
    let keys: Vec<&str> = entries(&map).iter().map(|(key, _)| key.as_str()).collect();
    assert_eq!(keys, ["2", "10", "b", "a", "02"]);
    let mut texts = ["b", "a", "\u{FFFF}", "\u{1F600}"];
    texts.sort_by(|a, b| utf16_order(a, b));
    assert_eq!(texts, ["a", "b", "\u{1F600}", "\u{FFFF}"]);
}

#[test]
fn the_clock_is_written_as_to_iso_string_writes_it() {
    let at = |millis: u64| iso_millis(UNIX_EPOCH + Duration::from_millis(millis));
    assert_eq!(at(0), "1970-01-01T00:00:00.000Z");
    assert_eq!(at(951_782_400_007), "2000-02-29T00:00:00.007Z");
    assert_eq!(at(1_735_689_599_999), "2024-12-31T23:59:59.999Z");
    assert_eq!(at(1_797_985_816_853), "2026-12-23T00:30:16.853Z");
}
