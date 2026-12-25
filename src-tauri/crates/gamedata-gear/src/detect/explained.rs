//! Why some numbers of a record reach no piece, one line each in `explained.txt`:
//! `subject|names|kind|why`. What can be checked is checked: a number said to repeat another, or
//! to have a given figure, is reported again once it stops doing so.

use std::collections::BTreeSet;

use super::Finding;
use crate::record::{hashed, Record};

const LIST: &str = include_str!("explained.txt");

// The kinds that claim nothing a record could contradict.
const TRUSTED: [&str; 3] = ["outside", "unsaid", "noted"];

#[derive(Debug)]
pub struct Line<'a> {
    pub subject: &'a str,
    pub names: Vec<&'a str>,
    pub kind: &'a str,
}

// A line without its reason is no explanation.
fn parse(line: &str) -> Option<Line<'_>> {
    let mut fields = line.splitn(4, '|');
    let subject = fields.next()?.trim();
    let names: Vec<&str> = fields.next()?.split_whitespace().collect();
    let kind = fields.next()?.trim();
    let why = fields.next()?.trim();
    (!names.is_empty() && !why.is_empty()).then_some(Line { subject, names, kind })
}

fn lines() -> impl Iterator<Item = Line<'static>> {
    LIST.lines().filter(|line| !line.starts_with('#')).filter_map(parse)
}

fn close(one: f64, other: f64) -> bool {
    (one - other).abs() < 1e-6
}

// Whether what the line claims about `name` is still so. A repeat only counts while what it
// repeats reaches a piece.
fn holds(line: &Line, record: &Record, used: &BTreeSet<String>, name: &str) -> bool {
    let value = record.value(name);
    match line.kind.split_once(' ') {
        Some(("same", other)) => {
            let taken = used.contains(other) || used.contains(&hashed(other));
            taken && value.zip(record.value(other)).is_some_and(|(one, two)| close(one, two))
        }
        Some(("is", figure)) => value.zip(figure.parse().ok()).is_some_and(|(one, two)| close(one, two)),
        _ => TRUSTED.contains(&line.kind),
    }
}

/// Whether a line accounts for `name` of this subject.
pub fn explains(subject: &str, record: &Record, used: &BTreeSet<String>, name: &str) -> bool {
    let mut mine = lines().filter(|line| line.subject == subject || line.subject == "*");
    mine.any(|line| line.names.contains(&name) && holds(&line, record, used, name))
}

/// Lines of this subject that no longer explain anything, so the list does not rot.
pub fn stale(subject: &str, idle: &[&str]) -> Vec<Finding> {
    let mine = lines().filter(|line| line.subject == subject);
    let gone = mine.flat_map(|line| line.names).filter(|name| !idle.contains(name));
    gone.map(|name| Finding::new(subject, format!("{name} is explained but no longer goes unread"))).collect()
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    fn record() -> Record {
        let value = |name: &str, value: f64| json!({"mName": name, "mValue": value});
        Record::item(&json!({"mDataValues": [value("A", 3.0), value("B", 3.0), value("C", 4.0)]}))
    }

    fn line(text: &str) -> Line<'_> {
        parse(text).expect("a line")
    }

    #[test]
    fn a_claim_is_checked_against_the_record() {
        let (record, used) = (record(), BTreeSet::from(["b".to_string()]));
        let holds = |text, name| holds(&line(text), &record, &used, name);
        assert!(holds("x|a|same b|copy", "a"));
        assert!(!holds("x|c|same b|copy", "c"));
        assert!(!holds("x|b|same a|copy", "b"), "nothing holds the one repeated");
        assert!(holds("x|a|is 3|the window", "a"));
        assert!(!holds("x|c|is 3|the window", "c"));
        assert!(holds("x|c|outside|wards", "c"));
        assert!(!holds("x|c|whatever|typo", "c"));
    }

    #[test]
    fn every_line_of_the_list_parses() {
        let written = LIST.lines().filter(|line| !line.starts_with('#') && !line.trim().is_empty()).count();
        assert_eq!(lines().count(), written);
    }
}
