//! A bonus the words do not time usually has its duration among the data values. Read only for
//! what a cast or a trigger starts, so that nothing turns permanent without a word.

use gamedata::kit::{BoostStat, Formula, Slot};

use crate::formula::Context;

// Durations of something else than the champion's own bonus.
const OTHERS: [&str; 36] = [
    "slow",
    "stun",
    "cc",
    "knock",
    "root",
    "charm",
    "fear",
    "taunt",
    "silence",
    "debuff",
    "shred",
    "mark",
    "reveal",
    "stealth",
    "invis",
    "untarget",
    "channel",
    "linger",
    "extension",
    "delay",
    "window",
    "suppress",
    "sleep",
    "ground",
    "min",
    "max",
    "passive",
    "ally",
    "increase",
    "vfx",
    "cooldown",
    "lockout",
    "toadd",
    "tooltip",
    "drain",
    "between",
];

/// The name's words that say which stat the duration belongs to.
fn words(stat: BoostStat) -> &'static [&'static str] {
    use BoostStat::*;
    match stat {
        AttackSpeed => &["attackspeed", "asduration"],
        MoveSpeed | FlatMoveSpeed => &["movespeed", "msduration", "haste", "speed"],
        Armor | MagicResist => &["resist", "armor"],
        DamageReduction => &["drduration", "damagereduction", "defense"],
        _ => &[],
    }
}

/// The first data value named one of these ways; the game writes huge numbers for "until".
fn found(ctx: &Context, named: impl Fn(&str) -> bool) -> Option<Formula> {
    let mut names: Vec<&str> = ctx
        .family
        .iter()
        .flat_map(|s| s.data_names())
        .filter(|name| {
            let name = name.to_ascii_lowercase();
            name.ends_with("duration") && !OTHERS.iter().any(|other| name.contains(other)) && named(&name)
        })
        .collect();
    names.dedup();
    let value = ctx.data(names.first()?)?;
    let endless = value.terms.iter().flat_map(|t| &t.coef).any(|c| *c >= 1000.0);
    (!endless && !value.terms.is_empty()).then_some(value)
}

/// The names a duration goes by when it names no stat, the surest first.
pub fn general(ctx: &Context, slot: Slot) -> Option<Formula> {
    let own = format!("{slot:?}duration").to_ascii_lowercase();
    let usual = [own.as_str(), "buffduration", "activeduration", "duration", "shieldduration", "zoneduration"];
    usual.iter().find_map(|wanted| found(ctx, |name| name == *wanted))
}

/// The time of a shield, which only its own name tells apart from the times of the rest.
pub fn shield(ctx: &Context) -> Option<Formula> {
    found(ctx, |name| name.contains("shield"))
}

pub fn of(ctx: &Context, stat: BoostStat, slot: Slot) -> Option<Formula> {
    let of_stat = found(ctx, |name| words(stat).iter().any(|w| name.contains(w)));
    of_stat.or_else(|| general(ctx, slot)).or_else(|| {
        // Only one duration of its own in the whole ability: it is this one.
        let mut names: Vec<&str> = ctx.family.iter().flat_map(|s| s.data_names()).collect();
        names.retain(|name| {
            let name = name.to_ascii_lowercase();
            name.ends_with("duration") && !OTHERS.iter().any(|other| name.contains(other))
        });
        names.dedup();
        (names.len() == 1).then(|| found(ctx, |_| true)).flatten()
    })
}
