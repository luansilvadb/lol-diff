//! A team composition: the team's style (engage, protect the carry, poke, pick, split push),
//! how to play it and its gaps (no frontline, one damage type…).

use gamedata::{Champion, DamageType};
use serde::Serialize;

use super::predicates::{has, has_cc, is_engager, is_frontline, is_hyper_carry, is_picker, is_poker, is_protector, is_split_pusher};
use crate::attributes::ChampionNumbers;
use crate::js::truthy;
use crate::{ParamValue, Params, TextKey};

/// Fewer known champions say nothing about the team's style; from three on even the gaps are
/// worth knowing mid-draft ("still no frontline").
const MIN_KNOWN: usize = 3;
const MIN_STYLE_MEMBERS: usize = 2;
// Below this share of the team's damage ratings the other damage type is too little to make the
// enemies buy both resists (an AP enchanter next to four AD champions).
const MIN_DAMAGE_SHARE: f64 = 0.25;
const MAX_LOW_CC: usize = 1;

pub(super) const MIXED: &str = "MIXED";

#[derive(Clone, Debug, PartialEq, Serialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub struct Composition {
    pub style: String,
    #[cfg_attr(test, ts(type = "TextKey[]"))]
    pub plan: Vec<TextKey>,
    #[cfg_attr(test, ts(type = "TextKey[]"))]
    pub warnings: Vec<TextKey>,
    #[cfg_attr(test, ts(type = "TextKey"))]
    pub enemy_line: TextKey,
}

pub(super) type Members = for<'a> fn(&[&'a Champion]) -> Vec<&'a Champion>;

fn only<'a>(team: &[&'a Champion], plays: fn(&Champion) -> bool) -> Vec<&'a Champion> {
    team.iter().copied().filter(|c| plays(c)).collect()
}

// A carry is protected only when someone protects it: both must be there. The team plays
// around one carry, so a second marksman does not make it more of a protect team.
fn protect_members<'a>(team: &[&'a Champion]) -> Vec<&'a Champion> {
    let carry = team.iter().copied().find(|c| is_hyper_carry(c));
    let protectors = only(team, is_protector);
    match carry {
        Some(carry) if !protectors.is_empty() => [vec![carry], protectors].concat(),
        _ => Vec::new(),
    }
}

// Style -> the champions that play it, in tie-break order (first wins a tie).
pub(super) const STYLES: &[(&str, Members)] = &[
    ("ENGAGE", |team| only(team, is_engager)),
    ("PROTECT", protect_members),
    ("POKE", |team| only(team, is_poker)),
    ("PICK", |team| only(team, is_picker)),
    ("SPLIT", |team| only(team, is_split_pusher)),
];

pub(super) fn plan_lines(style: &str) -> u32 {
    if style == MIXED { 2 } else { 3 }
}

fn damage_share(team: &[&Champion], kind: DamageType) -> f64 {
    let total = team.iter().fold(0.0, |s, c| s + c.rating("damage"));
    let part = team.iter().filter(|c| c.damage_type == kind).fold(0.0, |s, c| s + c.rating("damage"));
    if truthy(total) { part / total } else { 0.0 }
}

pub(super) type Gap = fn(&[&Champion]) -> bool;

// The gaps of a team, all that apply, in this order.
pub(super) const WARNINGS: &[(&str, Gap)] = &[
    ("comp.warn.noFrontline", |team| !team.iter().any(|c| is_frontline(Some(c)))),
    ("comp.warn.physicalOnly", |team| damage_share(team, DamageType::Ap) < MIN_DAMAGE_SHARE),
    ("comp.warn.magicOnly", |team| damage_share(team, DamageType::Ad) < MIN_DAMAGE_SHARE),
    ("comp.warn.noEngage", |team| !team.iter().any(|c| is_engager(c) || has(Some(c), &["CATCHER"]))),
    ("comp.warn.lowCC", |team| team.iter().filter(|c| has_cc(Some(c))).count() <= MAX_LOW_CC),
];

// The style with most members (at least MIN_STYLE_MEMBERS), else MIXED.
fn style_of<'a>(team: &[&'a Champion]) -> (&'static str, Vec<&'a Champion>) {
    let mut best = (MIXED, Vec::new());
    for (style, members_of) in STYLES {
        let members = members_of(team);
        if members.len() > best.1.len() {
            best = (style, members);
        }
    }
    if best.1.len() >= MIN_STYLE_MEMBERS { best } else { (MIXED, Vec::new()) }
}

/// The composition of the known champions of one team; None when fewer than three are known.
/// The plan and enemy line name the style's first member as {champ}.
pub fn team_composition(team: &[&Champion]) -> Option<Composition> {
    if team.len() < MIN_KNOWN {
        return None;
    }
    let (style, members) = style_of(team);
    let params: Params = members.first().map(|c| ("champ".to_string(), ParamValue::from(c.id.as_str()))).into_iter().collect();
    let named = |key: String| TextKey { key, params: Some(params.clone()) };
    let gaps = WARNINGS.iter().filter(|(_, applies)| applies(team));
    Some(Composition {
        style: style.to_string(),
        plan: (1..=plan_lines(style)).map(|line| named(format!("comp.plan.{style}.{line}"))).collect(),
        warnings: gaps.map(|(key, _)| TextKey::new(*key)).collect(),
        enemy_line: named(format!("comp.enemy.{style}")),
    })
}
