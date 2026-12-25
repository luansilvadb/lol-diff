//! Figures for the record, not checks: how long an answer takes and how much it moves with what
//! nobody knows exactly. In release, over the table of `coach typical`:
//!
//! `cargo test --release -p coach --test measure -- --ignored --nocapture --test-threads=1`

mod common;

use std::time::Instant;

use coach::{advise_with, appraise_match, Answer, Effort, Match, Seat, Typical};
use common::{team, world, Draw, World, LANES};
use fighters::Sheets;

const MATCHES: usize = 12;

fn table() -> Typical {
    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../target/typical/typical.json"
    );
    let text = std::fs::read_to_string(path).expect("run `coach typical` first");
    serde_json::from_str(&text).expect("a table")
}

/// Matches at different minutes: everybody known, as in a game.
fn matches(world: &World) -> Vec<Match> {
    let mut draw = Draw::new(2026);
    let minutes = [0.0, 6.0, 14.0, 22.0];
    let drawn = (0..MATCHES).map(|n| {
        let mut mine = team(world, &mut draw, |_| true);
        let me = mine.swap_remove(n % LANES.len());
        Match {
            minute: minutes[n % minutes.len()],
            me,
            allies: mine,
            enemies: team(world, &mut draw, |_| true),
            in_base: true,
            ..Match::default()
        }
    });
    drawn.collect()
}

fn ask(sheets: &Sheets, table: &Typical, known: &Match, effort: &Effort) -> (Answer, f64) {
    let begun = Instant::now();
    let answer = advise_with(sheets, table, known, effort).expect("a sheet");
    (answer, begun.elapsed().as_secs_f64() * 1000.0)
}

fn mean(values: &[f64]) -> f64 {
    values.iter().sum::<f64>() / values.len().max(1) as f64
}

/// How the answers to changed questions compare with those to the real ones: the same first
/// target, the same first purchase, and the seconds lost by following them in the real match.
fn compare(name: &str, sheets: &Sheets, table: &Typical, all: &[(Match, Answer, Answer)]) {
    let (mut target, mut buy, mut lost) = (0, 0, Vec::new());
    for (known, right, other) in all {
        target += usize::from(right.order.first() == other.order.first());
        buy += usize::from(right.buy_now.buy.first() == other.buy_now.buy.first());
        let orders = [right.order.clone(), other.order.clone()];
        let worth = appraise_match(sheets, table, known, &Effort::default(), &orders);
        lost.extend(worth.map(|w| (w[0] - w[1]) / w[0].max(0.1) * 100.0));
    }
    let worst = lost.iter().copied().fold(f64::NEG_INFINITY, f64::max);
    println!(
        "{name}: same first target {target}/{0}, same first purchase {buy}/{0}, value lost {1:.1}% on average, {worst:.1}% at worst",
        all.len(),
        mean(&lost)
    );
}

#[test]
#[ignore = "a measurement: run it in release"]
fn time_and_questions() {
    let Some(world) = world() else { return };
    let table = table();
    for (name, unknown) in [("everybody known", false), ("only me known", true)] {
        let (mut full, mut kept, mut calls, mut few) = (vec![], vec![], vec![], vec![]);
        for mut known in matches(world) {
            if unknown {
                (known.allies, known.enemies) = (Vec::new(), Vec::new());
            }
            let (answer, took) = ask(&world.sheets, &table, &known, &Effort::default());
            full.push(took);
            calls.push(answer.calls as f64);
            known.previous = Some(answer.previous);
            let (again, took) = ask(&world.sheets, &table, &known, &Effort::default());
            assert!(again.kept);
            kept.push(took);
            few.push(again.calls as f64);
        }
        println!(
            "{name}: {:.0} ms and {:.0} questions, at most {:.0} ms; when it only stands, {:.0} ms and {:.0} questions",
            mean(&full),
            mean(&calls),
            full.iter().copied().fold(0.0, f64::max),
            mean(&kept),
            mean(&few)
        );
    }
}

#[test]
#[ignore = "a measurement: run it in release"]
fn twenty_percent_of_gold() {
    let Some(world) = world() else { return };
    let table = table();
    let mut all = Vec::new();
    for known in matches(world)
        .into_iter()
        .filter(|known| known.minute > 0.0)
    {
        let (right, _) = ask(&world.sheets, &table, &known, &Effort::default());
        for factor in [0.8, 1.2] {
            let lane = known.me.lane.expect("drawn with a lane");
            let gold = coach::usual_gold(lane, known.minute);
            let me = Seat {
                earned: Some(gold * factor),
                ..known.me.clone()
            };
            let other = Match {
                me,
                ..known.clone()
            };
            let (other, _) = ask(&world.sheets, &table, &other, &Effort::default());
            all.push((known.clone(), right.clone(), other));
        }
    }
    compare("20% less or more gold", &world.sheets, &table, &all);
}

/// Every champion with every attribute up to 1% off.
fn shaken(world: &World, draw: &mut Draw) -> Sheets {
    let mut champions = world.champions.clone();
    for champion in &mut champions {
        for (name, value) in &mut champion.stats {
            if name != "attackrange" {
                *value *= 0.99 + 0.02 * draw.below(1001) as f64 / 1000.0;
            }
        }
    }
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../../target/kits/kits.json");
    let kits = std::fs::read_to_string(path).expect("kits.json");
    let kits = serde_json::from_str(&kits).expect("kits.json");
    Sheets::new(&champions, kits, world.gear.clone())
}

#[test]
#[ignore = "a measurement: run it in release"]
fn one_percent_of_noise_and_other_ways_of_asking() {
    let Some(world) = world() else { return };
    let table = table();
    let sheets = shaken(world, &mut Draw::new(1));
    let usual = Effort::default();
    let steady = Effort {
        steady: true,
        ..usual
    };
    let more = Effort {
        lineups: 11,
        ..usual
    };
    let (mut noise, mut calm, mut calm_noise, mut wide) = (vec![], vec![], vec![], vec![]);
    for known in matches(world) {
        let (right, _) = ask(&world.sheets, &table, &known, &usual);
        let (other, _) = ask(&sheets, &table, &known, &usual);
        noise.push((known.clone(), right.clone(), other));
        let (still, _) = ask(&world.sheets, &table, &known, &steady);
        let (other, _) = ask(&sheets, &table, &known, &steady);
        calm.push((known.clone(), right, still.clone()));
        calm_noise.push((known.clone(), still, other));
        let alone = Match {
            allies: Vec::new(),
            enemies: Vec::new(),
            ..known
        };
        let (few, _) = ask(&world.sheets, &table, &alone, &usual);
        let (many, _) = ask(&world.sheets, &table, &alone, &more);
        wide.push((alone, few, many));
    }
    compare("1% of noise", &world.sheets, &table, &noise);
    compare(
        "1% of noise, steady fights",
        &world.sheets,
        &table,
        &calm_noise,
    );
    compare("steady against usual", &world.sheets, &table, &calm);
    compare(
        "11 line-ups against the usual",
        &world.sheets,
        &table,
        &wide,
    );
}
