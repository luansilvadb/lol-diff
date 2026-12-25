//! The game client's `items.json` as a second witness: the stats it shows and the effects it
//! names must be the sheet's.

use gamedata::gear::{GearStat, ItemSheet};
use lazy_regex::{regex, regex_captures};
use serde_json::Value as Json;

use super::Finding;
use crate::sources::Sources;
use crate::text::{blocks, effects_of, plain, Block};

#[rustfmt::skip]
const LABELS: [(&str, GearStat); 24] = [
    ("Attack Damage", GearStat::AttackDamage), ("Ability Power", GearStat::AbilityPower),
    ("Health", GearStat::Health), ("Mana", GearStat::Mana), ("Armor", GearStat::Armor),
    ("Magic Resist", GearStat::MagicResist), ("Attack Speed", GearStat::AttackSpeed),
    ("Critical Strike Chance", GearStat::CritChance), ("Critical Strike Damage", GearStat::CritDamage),
    ("Move Speed", GearStat::MoveSpeed), ("Ability Haste", GearStat::AbilityHaste),
    ("Lethality", GearStat::Lethality), ("Armor Penetration", GearStat::ArmorPenPercent),
    ("Magic Penetration", GearStat::MagicPen), ("Life Steal", GearStat::LifeSteal),
    ("Omnivamp", GearStat::Omnivamp), ("Heal and Shield Power", GearStat::HealShieldPower),
    ("Tenacity", GearStat::Tenacity), ("Slow Resist", GearStat::SlowResist),
    ("Base Health Regen", GearStat::BaseHealthRegenPercent),
    ("Base Mana Regen", GearStat::BaseManaRegenPercent),
    ("Gold Per 10 Seconds", GearStat::GoldPer10), ("Health Regen", GearStat::HealthPerSecond),
    ("Mana Regen", GearStat::ManaPerSecond),
];

fn client(sources: &Sources, id: u32) -> Option<&str> {
    let items = sources.client_items.as_array()?;
    let found = items.iter().find(|item| item.get("id").and_then(Json::as_u64) == Some(u64::from(id)))?;
    found.get("description").and_then(Json::as_str)
}

// A line like `<attention> 25%</attention> Move Speed`: percent turns two stats into another one.
fn stat_line(line: &str) -> Option<(GearStat, f64)> {
    let line = plain(line);
    let (_, number, percent, label) = regex_captures!(r"^\s*([\d.]+)\s*(%?)\s*(.+?)\s*$", &line)?;
    let (_, stat) = LABELS.iter().find(|(name, _)| *name == label)?;
    let value: f64 = number.parse().ok()?;
    if percent.is_empty() {
        return Some((*stat, value));
    }
    let stat = match stat {
        GearStat::MoveSpeed => GearStat::MoveSpeedPercent,
        GearStat::MagicPen => GearStat::MagicPenPercent,
        other => *other,
    };
    Some((stat, value / 100.0))
}

pub fn stats(sources: &Sources, sheet: &ItemSheet) -> Vec<Finding> {
    let Some(description) = client(sources, sheet.id) else { return Vec::new() };
    let Some(shown) = regex!(r"(?s)<stats>(.*?)</stats>").captures(description) else { return Vec::new() };
    let shown = shown.get(1).map_or("", |m| m.as_str());
    let mut found = Vec::new();
    let mut seen = Vec::new();
    for line in regex!(r"<br\s*/?>").split(shown).filter(|line| !plain(line).is_empty()) {
        let Some((stat, value)) = stat_line(line) else {
            found.push(Finding::new(&sheet.name, format!("the client shows a stat not read: {}", plain(line))));
            continue;
        };
        seen.push(stat);
        // Regeneration is shown per five seconds where the record holds it per second.
        let held = sheet.stats.get(&stat).copied().unwrap_or(0.0);
        if (held - value).abs() > 0.001 {
            found.push(Finding::new(&sheet.name, format!("{stat:?} is {held} here, {value} on the client")));
        }
    }
    // Regeneration and slow resistance are often told in a passive instead of the stats.
    let told = [GearStat::HealthPerSecond, GearStat::ManaPerSecond, GearStat::SlowResist];
    let extra = sheet.stats.keys().filter(|stat| !seen.contains(stat) && !told.contains(stat));
    found.extend(extra.map(|stat| Finding::new(&sheet.name, format!("{stat:?} is not on the client's stats"))));
    found
}

pub fn headings(sources: &Sources, sheet: &ItemSheet, ours: &[Block]) -> Vec<Finding> {
    let Some(description) = client(sources, sheet.id) else { return Vec::new() };
    let theirs = blocks(&effects_of(description), &sheet.name);
    let missing = theirs.iter().filter(|block| {
        // Text outside any heading is filed under the item's name and names no effect.
        let named = block.name != "ACTIVE" && block.name != sheet.name;
        named && !ours.iter().any(|known| known.name.eq_ignore_ascii_case(&block.name))
    });
    missing
        .map(|block| Finding::new(&sheet.name, format!("the client names {}, the game text does not", block.name)))
        .collect()
}
