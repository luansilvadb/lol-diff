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

fn measure(ability: &Value) -> Measure {
    let rank = ability.get("ranks").and_then(Value::as_u64).and_then(|rank| u8::try_from(rank).ok()).unwrap_or(1);
    let value = |formula: &Formula| formula.value(rank, LEVEL, &figure);
    let hits = ability.get("hits").and_then(Value::as_array).into_iter().flatten();
    let plain = hits
        .filter_map(|hit| Landing::deserialize(hit).ok())
        .filter(|hit| is_damage(hit.kind) && hit.when == When::Always);
    plain.fold(Measure::default(), |total, hit| {
        let ticks = match &hit.timing {
            Timing::Every { interval, seconds: Some(seconds) } if *interval > 0.0 => {
                (value(seconds) / interval).max(1.0)
            }
            _ => 1.0,
        };
        let times = hit.count * ticks;
        Measure { hits: total.hits + times, damage: total.damage + value(&hit.formula) * times }
    })
}

/// Each ability of a champion's sheet by its key and form ("Q", "R Spider").
pub(super) fn abilities(kit: &Value) -> BTreeMap<String, Measure> {
    let mut all: BTreeMap<String, Measure> = BTreeMap::new();
    for ability in kit.get("abilities").and_then(Value::as_array).into_iter().flatten() {
        let text = |field| ability.get(field).and_then(Value::as_str);
        let name = [text("slot"), text("form")].into_iter().flatten().collect::<Vec<_>>().join(" ");
        let found = measure(ability);
        let total = all.entry(name).or_default();
        total.hits += found.hits;
        total.damage += found.damage;
    }
    all
}

/// Whether anything in the sheet deals damage, in an ability or in a mechanic of any kind.
pub(super) fn deals_damage(sheet: &Value) -> bool {
    match sheet {
        Value::Object(map) => {
            let kind = map.get("kind").and_then(Value::as_str);
            let hit = matches!(kind, Some("Physical" | "Magic" | "True")) && map.contains_key("formula");
            hit || map.values().any(deals_damage)
        }
        Value::Array(list) => list.iter().any(deals_damage),
        _ => false,
    }
}
