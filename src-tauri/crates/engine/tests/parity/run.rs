//! Reading case files and databases, comparing and counting.

use std::collections::{BTreeMap, HashMap};
use std::fs;
use std::path::{Path, PathBuf};

use engine::Db;
use serde::de::DeserializeOwned;
use serde::Deserialize;
use serde_json::value::RawValue;
use serde_json::Value;

use crate::calls::{self, Answer};

#[derive(Deserialize)]
struct Case<'a> {
    #[serde(rename = "fn")]
    name: String,
    db: String,
    // The arguments carry fields the engine ignores.
    #[serde(default)]
    loose: bool,
    #[serde(borrow)]
    args: &'a RawValue,
    #[serde(borrow)]
    ok: Option<&'a RawValue>,
    err: Option<String>,
}

#[derive(Default)]
struct Count {
    cases: usize,
    // How many of them the TypeScript engine refused.
    refused: usize,
    differences: usize,
}

#[derive(Default)]
pub struct Report {
    by_function: BTreeMap<String, Count>,
    by_database: BTreeMap<String, Count>,
    examples: Vec<String>,
}

impl Report {
    pub fn print(&self) {
        for (title, counts) in [("function", &self.by_function), ("database", &self.by_database)] {
            println!("{title:<20} {:>8} {:>8} {:>11}", "cases", "refused", "differences");
            for (name, count) in counts {
                println!("{name:<20} {:>8} {:>8} {:>11}", count.cases, count.refused, count.differences);
            }
        }
        let cases: usize = self.by_function.values().map(|c| c.cases).sum();
        let differences: usize = self.by_function.values().map(|c| c.differences).sum();
        println!("total: {cases} cases, {differences} differences");
    }

    pub fn assert_equal(&self) {
        assert!(!self.by_function.is_empty(), "no cases were run");
        assert!(self.examples.is_empty(), "differences:\n{}", self.examples.join("\n"));
    }
}

fn parse<T: DeserializeOwned>(path: PathBuf) -> T {
    let text = fs::read_to_string(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
    serde_json::from_str(&text).unwrap_or_else(|e| panic!("{}: {e}", path.display()))
}

// Strictly: a file that does not parse would otherwise count as empty and hide differences.
fn database(dir: &Path) -> Db {
    Db::new(gamedata::RawDatabase {
        meta: parse(dir.join("meta.json")),
        champions: parse(dir.join("champions.json")),
        items: parse(dir.join("items.json")),
        runes: parse(dir.join("runes.json")),
        summoners: parse(dir.join("summoners.json")),
    })
}

// Where two texts first differ, with some of what surrounds it.
fn around(left: &str, right: &str) -> (String, String) {
    let at = left.bytes().zip(right.bytes()).take_while(|(a, b)| a == b).count();
    let cut = |text: &str| {
        let bytes = text.as_bytes();
        let (from, to) = (at.saturating_sub(80).min(bytes.len()), (at + 160).min(bytes.len()));
        String::from_utf8_lossy(&bytes[from..to]).into_owned()
    };
    (cut(left), cut(right))
}

// What is wrong with this crate's answer to a case, if anything.
fn difference(db: &Db, case: &Case) -> Option<String> {
    let args = case.args.get();
    let expected = case.ok.map_or("null", RawValue::get);
    match calls::answer(db, &case.name, args, expected) {
        Answer::Unreadable(error) => Some(format!("the arguments do not parse: {error}")),
        Answer::Refused(error) => match &case.err {
            // The engine's own message is the same; the others are JavaScript's TypeErrors.
            Some(message) if message.starts_with("Unknown champion") && *message != error.to_string() => {
                Some(format!("TypeScript said {message:?}, Rust {error}"))
            }
            Some(_) => None,
            None => Some(format!("Rust refused ({error}), TypeScript answered {}", around(expected, "").0)),
        },
        Answer::Known(true) => None,
        Answer::Known(false) => Some("the table differs".to_string()),
        Answer::Given { json, request } => {
            if let Some(message) = &case.err {
                return Some(format!("TypeScript threw {message:?}, Rust answered {}", around(&json, "").0));
            }
            if json != expected {
                let (ts, rust) = around(expected, &json);
                return Some(format!("\n  TS   …{ts}\n  Rust …{rust}"));
            }
            let value = |text: &str| serde_json::from_str::<Value>(text).ok();
            let lossy = request.filter(|request| !case.loose && value(request) != value(args));
            lossy.map(|request| format!("the request does not round-trip:\n  {args}\n  {request}"))
        }
    }
}

pub fn compare(databases: &Path, files: &[PathBuf]) -> Report {
    let mut report = Report::default();
    let mut loaded: HashMap<String, Db> = HashMap::new();
    for file in files {
        let text = fs::read_to_string(file).unwrap_or_else(|e| panic!("{}: {e}", file.display()));
        for (number, line) in text.lines().enumerate() {
            let case: Case = serde_json::from_str(line).unwrap_or_else(|e| panic!("{}:{}: {e}", file.display(), number + 1));
            let db = loaded.entry(case.db.clone()).or_insert_with(|| database(&databases.join(&case.db)));
            let wrong = difference(db, &case);
            for (counts, key) in [(&mut report.by_function, &case.name), (&mut report.by_database, &case.db)] {
                let count = counts.entry(key.clone()).or_default();
                count.cases += 1;
                count.refused += usize::from(case.err.is_some());
                count.differences += usize::from(wrong.is_some());
            }
            if let Some(wrong) = wrong.filter(|_| report.examples.len() < 25) {
                report.examples.push(format!("{}:{} {}: {wrong}", file.display(), number + 1, case.name));
            }
        }
    }
    report
}
