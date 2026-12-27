//! What the measurements have in common: the table the app comes with, a dozen drawn matches,
//! and how far one answer is from another.

use std::time::Instant;

use coach::{advise_with, appraise_match, Answer, Effort, Match, Typical};
use fighters::Sheets;

use super::{team, Draw, World, LANES};

const MATCHES: usize = 12;

pub fn table() -> Typical {
    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../../resources/data/typical.json"
    );
    let text = std::fs::read_to_string(path).expect("run `npm run fetch-data` first");
    serde_json::from_str(&text).expect("a table")
}

/// Matches at different minutes: everybody known, as in a game. `LOLDIFF_SEED` draws others, to
/// see that what holds for these holds for any.
pub fn matches(world: &World) -> Vec<Match> {
    let seed = std::env::var("LOLDIFF_SEED").ok();
    let seed = seed.and_then(|text| text.parse().ok());
    let mut draw = Draw::new(seed.unwrap_or(2026));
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

/// The usual effort, on as many threads as `LOLDIFF_THREADS` says when the machine is shared.
pub fn effort() -> Effort {
    let mut effort = Effort::default();
    let named = std::env::var("LOLDIFF_THREADS").ok();
    if let Some(threads) = named.and_then(|text| text.parse().ok()) {
        effort.planner.threads = threads;
    }
    effort
}

pub fn ask(sheets: &Sheets, table: &Typical, known: &Match, effort: &Effort) -> (Answer, f64) {
    let begun = Instant::now();
    let answer = advise_with(sheets, table, known, effort).expect("a sheet");
    (answer, begun.elapsed().as_secs_f64() * 1000.0)
}

pub fn mean(values: &[f64]) -> f64 {
    values.iter().sum::<f64>() / values.len().max(1) as f64
}

/// How the answers to changed questions compare with those to the real ones: the same first
/// target, the same first purchase, and the seconds lost by following them in the real match.
pub fn compare(name: &str, sheets: &Sheets, table: &Typical, all: &[(Match, Answer, Answer)]) {
    let (mut target, mut buy, mut lost) = (0, 0, Vec::new());
    for (known, right, other) in all {
        target += usize::from(right.order.first() == other.order.first());
        buy += usize::from(right.buy_now.buy.first() == other.buy_now.buy.first());
        let orders = [right.order.clone(), other.order.clone()];
        let worth = appraise_match(sheets, table, known, &effort(), &orders);
        lost.extend(worth.map(|w| (w[0] - w[1]) / w[0].max(0.1) * 100.0));
    }
    let worst = lost.iter().copied().fold(f64::NEG_INFINITY, f64::max);
    println!(
        "{name}: same first target {target}/{0}, same first purchase {buy}/{0}, value lost {1:.1}% on average, {worst:.1}% at worst",
        all.len(),
        mean(&lost)
    );
}
