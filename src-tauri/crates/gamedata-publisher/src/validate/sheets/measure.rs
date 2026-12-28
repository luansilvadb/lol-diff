//! What a champion's sheet says in a few numbers, so that two readings of it can be compared. Only
//! what is needed is read, hit by hit: the published sheets may come from an older reading, with
//! parts this code no longer has or does not know yet.

use std::collections::BTreeMap;
use std::fmt;

use gamedata::kit::{Factor, Formula, HitKind, Scope, Stat, Timing, When};
use serde::Deserialize;
use serde_json::Value;

/// The champion level the numbers are worked out at.
const LEVEL: u8 = 18;

/// One ability in a plain fight: how many times it lands on a target and what that adds up to, at
/// its last rank and with round figures for the stats.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(super) struct Measure {
    pub hits: f64,
    pub damage: f64,
}

impl fmt::Display for Measure {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{:.0} hits for {:.0}", self.hits, self.damage)
    }
}

fn once() -> f64 {
    1.0
}

#[derive(Deserialize)]
struct Landing {
    kind: HitKind,
    formula: Formula,
    #[serde(default)]
    timing: Timing,
    #[serde(default)]
    when: When,
    #[serde(default = "once")]
    count: f64,
}

// Only the ratio between two readings matters: what counts is that no term is multiplied by zero,
// and that a number read off another scope of a stat shows.
fn figure(factor: &Factor) -> f64 {
    match factor {
        Factor::Stat(stat) => {
            let whole = match stat.stat {
                Stat::Health | Stat::CurrentHealth | Stat::MissingHealth => 2000.0,
                Stat::CurrentHealthFraction | Stat::MissingHealthFraction | Stat::CritChance => 0.5,
                Stat::AttackSpeed | Stat::CooldownMultiplier => 1.0,
                Stat::CritDamage => 2.0,
                _ => 200.0,
            };
            if stat.scope == Scope::Total {
                whole
            } else {
                whole / 2.0
            }
        }
        Factor::Stacks(_) => 10.0,
        // Parts are worked out by the formula itself.
        _ => 1.0,
    }
}

fn is_damage(kind: HitKind) -> bool {
    matches!(kind, HitKind::Physical | HitKind::Magic | HitKind::True)
}

// What one hit adds and when; None for what is not damage.
pub(super) fn landing(hit: &Value, rank: u8) -> Option<(When, Measure)> {
    let value = |formula: &Formula| formula.value(rank, LEVEL, &figure);
    let hit = Landing::deserialize(hit).ok().filter(|hit| is_damage(hit.kind))?;
    let ticks = match &hit.timing {
        Timing::Every { interval, seconds: Some(seconds) } if *interval > 0.0 => (value(seconds) / interval).max(1.0),
        _ => 1.0,
    };
    let times = hit.count * ticks;
    Some((hit.when, Measure { hits: times, damage: value(&hit.formula) * times }))
}

#[derive(Deserialize)]
struct Again {
    of: HitKind,
    kind: HitKind,
    share: Formula,
}

// The share of other damage that `piece` deals on top of it. A share `of` no damage only turns part
// of a hit into another kind, and adds none.
pub(super) fn dealt_again(piece: &Value) -> Option<f64> {
    let again = Again::deserialize(piece).ok().filter(|again| is_damage(again.of) && is_damage(again.kind))?;
    Some(again.share.value(u8::MAX, LEVEL, &figure))
}

// What the hits of `holder` (an ability or a piece) add up to in a plain fight.
fn measure(holder: &Value, rank: u8) -> Measure {
    let hits = holder.get("hits").and_then(Value::as_array).into_iter().flatten();
    let always = hits.filter_map(|hit| landing(hit, rank)).filter(|(when, _)| *when == When::Always);
    always.fold(Measure::default(), |total, (_, hit)| Measure {
        hits: total.hits + hit.hits,
        damage: total.damage + hit.damage,
    })
}

// The entries of one of the lists of a sheet.
pub(super) fn listed<'a>(kit: &'a Value, list: &str) -> impl Iterator<Item = &'a Value> {
    kit.get(list).and_then(Value::as_array).into_iter().flatten()
}

// An ability by its key and form ("Q", "R Spider").
pub(super) fn name(ability: &Value) -> String {
    let text = |field| ability.get(field).and_then(Value::as_str);
    [text("slot"), text("form")].into_iter().flatten().collect::<Vec<_>>().join(" ")
}

fn add(all: &mut BTreeMap<String, Measure>, name: String, found: Measure) {
    let total = all.entry(name).or_default();
    total.hits += found.hits;
    total.damage += found.damage;
}

/// Each ability of a champion's sheet, by its name.
pub(super) fn abilities(kit: &Value) -> BTreeMap<String, Measure> {
    let mut all = BTreeMap::new();
    for ability in listed(kit, "abilities") {
        let rank = ability.get("ranks").and_then(Value::as_u64).and_then(|rank| u8::try_from(rank).ok()).unwrap_or(1);
        add(&mut all, name(ability), measure(ability, rank));
    }
    all
}

/// The same with what only lands while the stacks are full, which is the passive's.
pub(super) fn with_full_stacks(kit: &Value) -> BTreeMap<String, Measure> {
    let mut all = abilities(kit);
    for piece in listed(kit, "mechanics").filter_map(|piece| piece.get("AtMaxStacks")) {
        add(&mut all, "P".to_string(), measure(piece, 1));
    }
    all
}
