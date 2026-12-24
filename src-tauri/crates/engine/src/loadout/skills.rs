//! Summoner spells by role and ability max order by class.

use std::collections::HashMap;

use gamedata::{Champion, ChampionSpell};
use serde::Serialize;

use crate::archetypes::has_archetype;
use crate::js::descending;
use crate::knowledge::known_max_order;
use crate::{BuildClass, SkillOrder, Threats};

#[derive(Debug, Serialize)]
pub struct SpellPick {
    // Data Dragon spell keys.
    pub spells: [&'static str; 2],
    pub reason: &'static str,
}

// Flash's partner spell and the loadout.* reason.
fn second_spell(cls: BuildClass, role: Option<&str>, laner: Option<&Champion>, t: &Threats) -> (&'static str, &'static str) {
    use BuildClass as C;
    let squishy = matches!(cls, C::Marksman | C::MageBurst | C::MageArtillery | C::MageBattle | C::Enchanter);
    match role {
        Some("JUNGLE") => return ("SummonerSmite", "loadout.smite"),
        Some("BOTTOM") => {
            return if t.cc >= 2.2 { ("SummonerBoost", "loadout.cleanse") } else { ("SummonerHeal", "loadout.heal") };
        }
        Some("SUPPORT") => {
            return if cls == C::Enchanter && t.burst_ad + t.burst_ap >= 0.25 {
                ("SummonerExhaust", "loadout.exhaust")
            } else {
                ("SummonerDot", "loadout.ignite")
            };
        }
        Some("MIDDLE") => {
            if matches!(cls, C::AssassinAd | C::MageBurst) {
                return ("SummonerDot", "loadout.ignite");
            }
            if squishy && laner.is_some_and(|l| has_archetype(l, &["ASSASSIN"])) {
                return ("SummonerBarrier", "loadout.barrier");
            }
        }
        _ => {}
    }
    ("SummonerTeleport", "loadout.teleport")
}

pub fn pick_spells(cls: BuildClass, role: Option<&str>, laner: Option<&Champion>, t: &Threats) -> SpellPick {
    let (other, reason) = second_spell(cls, role, laner, t);
    SpellPick { spells: ["SummonerFlash", other], reason }
}

// The matches of /heal|shield/g.
fn count_protection(text: &str) -> usize {
    text.matches("heal").count() + text.matches("shield").count()
}

fn ability_priority(spell: &ChampionSpell, cls: BuildClass) -> f64 {
    let labels = spell.labels.join(" ").to_lowercase();
    let mut score = labels.matches("damage").count() as f64 * 2.0;
    if matches!(cls, BuildClass::Enchanter | BuildClass::SupportTank) {
        score += count_protection(&labels) as f64 * 2.5;
    }
    if labels.contains("cooldown") {
        score += 0.5;
    }
    score
}

fn computed_order(basics: &[ChampionSpell], cls: BuildClass) -> Vec<String> {
    let mut scored: Vec<(&str, f64)> = basics
        .iter()
        .enumerate()
        .map(|(i, s)| (s.key.as_str(), ability_priority(s, cls) - i as f64 * 0.01))
        .collect();
    scored.sort_by(|a, b| descending(a.1, b.1));
    scored.into_iter().map(|(key, _)| key.to_string()).collect()
}

// Level by level: the ultimate at 6, 11 and 16, one of each basic first, then the max order.
fn level_up(order: &[String]) -> Vec<String> {
    // A key other than Q, W, E or R has no rank to compare: NaN, as `undefined` is.
    let mut ranks: HashMap<&str, f64> = [("Q", 0.0), ("W", 0.0), ("E", 0.0), ("R", 0.0)].into();
    let mut levels = Vec::new();
    for level in 1u32..=18 {
        let open = |ranks: &HashMap<&str, f64>, key: &String, cap: f64| {
            let rank = ranks.get(key.as_str()).copied().unwrap_or(f64::NAN);
            rank < 5.0 && rank < cap
        };
        let key: &str = if matches!(level, 6 | 11 | 16) {
            "R"
        } else if level <= 3 {
            order.get(level as usize - 1).map_or("", String::as_str)
        } else {
            let cap = (f64::from(level) / 2.0).ceil();
            // An empty key counts as no key, as in TypeScript.
            let found = |cap| order.iter().find(|k| open(&ranks, k, cap)).filter(|k| !k.is_empty());
            found(cap).or_else(|| found(5.0)).or_else(|| order.first()).map_or("", String::as_str)
        };
        let rank = ranks.get(key).copied().unwrap_or(f64::NAN);
        ranks.insert(key, rank + 1.0);
        levels.push(key.to_string());
    }
    levels
}

pub fn skill_order(champ: &Champion, cls: BuildClass, role: Option<&str>) -> SkillOrder {
    let basics = &champ.spells[..champ.spells.len().min(3)];
    let fixed = known_max_order(&champ.id, role);
    let max = fixed.map_or_else(|| computed_order(basics, cls), |order| order.chars().map(String::from).collect());
    let ultimate = champ.spells.get(3).is_some_and(|r| r.maxrank == 3);
    let standard = ultimate && basics.iter().all(|s| s.maxrank == 5);
    let levels = standard.then(|| level_up(&max));
    SkillOrder { max, levels, known: fixed.is_some() }
}
