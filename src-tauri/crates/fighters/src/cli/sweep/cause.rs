//! Why a fighter stands at an end of the list: what its sheet does not say ("ficha"), what the
//! translation leaves out or guesses ("tradução"), or simply how the champion is ("jogo").

use combat::Effect;
use fighters::{prepare, LeftOut, Sheets, Why};
use serde_json::{json, Value};

use super::measure::DUMMY;
use super::run::{person, Row};

/// A missing amount under this share of the measure does not explain it.
const MATTERS: f64 = 0.1;
/// Seconds the simulator counts at most, for one side to take down the other.
const LONGEST: f64 = 120.0;
/// Words of what keeps a champion alive, and of what neither hurts nor protects.
const PROTECTS: [&str; 9] =
    ["Heal", "Shield", "Armor", "MagicResist", "Reduction", "LifeSteal", "Leech", "Invulnerable", "Undying"];
const MOVES: [&str; 5] = ["MoveSpeed", "dash", "KnockBack", "Ground", "Invisible"];

#[derive(Clone, Copy, PartialEq)]
pub enum End {
    Largest,
    Smallest,
}

/// Whether a note is about what the measure looks at; the last of them is how long one stands.
fn concerns(left: &LeftOut, measure: usize) -> bool {
    let about = |words: &[&str]| words.iter().any(|word| left.what.contains(word));
    !about(&MOVES) && about(&PROTECTS) == (super::measure::NAMES[measure] == "stands")
}

/// The part of the work a note belongs to; none when it is how the game is.
fn blame(why: Why) -> Option<&'static str> {
    match why {
        Why::Unresolved | Why::UnknownCount | Why::Conditional | Why::BestCase => Some("ficha"),
        Why::Guessed | Why::NoWord | Why::NoRoom | Why::OtherForm => Some("tradução"),
        Why::OutsideFights | Why::NoAlly => None,
    }
}

/// `line` with the cause of the `row` being there and the notes that say so.
pub fn explain(sheets: &Sheets, row: &Row, measure: usize, end: End, mut line: Value) -> Value {
    let notes = notes(sheets, row);
    // What is missing cannot make a fighter strong, nor what was put in by a guess make it weak.
    let explains = |left: &&LeftOut| {
        let matters = left.size == 0.0 || left.why == Why::Guessed || left.size >= MATTERS * row.of[measure];
        left.why.is_missing() == (end == End::Smallest) && concerns(left, measure) && matters
    };
    let mut to_blame: Vec<(&LeftOut, &str)> =
        notes.iter().filter(explains).filter_map(|left| Some((left, blame(left.why)?))).collect();
    // The heaviest first; without a figure there is nothing to weigh.
    to_blame.sort_by(|(a, _), (b, _)| b.size.total_cmp(&a.size));
    line["cause"] = json!(to_blame.first().map_or("jogo", |(_, cause)| cause));
    let mut because: Vec<String> = to_blame.iter().map(|(left, _)| left.to_string()).collect();
    if end == End::Smallest && super::measure::NAMES[measure] == "combo" {
        because.extend(outside_the_combo(sheets, row));
    }
    let name = super::measure::NAMES[measure];
    if name == "dps" && row.of[measure] <= DUMMY / LONGEST || name == "stands" && row.of[measure] >= LONGEST {
        because.push(format!("the simulator stops counting at {LONGEST} s"));
    }
    line["because"] = json!(because);
    line
}

fn notes(sheets: &Sheets, row: &Row) -> Vec<LeftOut> {
    let Some(prepared) = prepare(sheets, &person(&row.champion, row.level)) else { return Vec::new() };
    let held: Vec<(u32, f64)> = row.id.iter().map(|id| (*id, 0.0)).collect();
    let of_items = held.iter().flat_map(|(id, _)| prepared.item_left_out(*id));
    let (_, origins) = prepared.explained(&held);
    prepared.left_out().iter().cloned().chain(of_items).chain(origins.dropped).collect()
}

/// The combo counts keys and one attack: marks and hits every so many attacks are not in it.
fn outside_the_combo(sheets: &Sheets, row: &Row) -> Option<String> {
    let fighter = prepare(sheets, &person(&row.champion, row.level))?.with(&[]);
    let waits = |effect: &&Effect| {
        matches!(effect, Effect::Mark { .. } | Effect::EveryNth { .. } | Effect::Proxy { .. } | Effect::Burn { .. })
    };
    let waiting = fighter.effects.iter().filter(waits).count();
    (waiting > 0).then(|| format!("{waiting} effects deal damage this measure does not count"))
}

/// How many of the ends each cause explains.
pub fn count(measures: &Value) -> Value {
    fn walk(value: &Value, tally: &mut std::collections::BTreeMap<String, u32>) {
        match value {
            Value::Object(fields) => {
                if let Some(cause) = fields.get("cause").and_then(Value::as_str) {
                    *tally.entry(cause.to_string()).or_default() += 1;
                }
                fields.values().for_each(|value| walk(value, tally));
            }
            Value::Array(all) => all.iter().for_each(|value| walk(value, tally)),
            _ => {}
        }
    }
    let mut tally = Default::default();
    walk(measures, &mut tally);
    json!(tally)
}
