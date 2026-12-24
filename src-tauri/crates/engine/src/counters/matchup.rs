//! How well one champion plays into another in a role: curated matchup knowledge, archetype
//! matchups and ability traits (range, CC, mobility, %HP damage…). Score 0–100 plus reasons.

use gamedata::Champion;
use serde::Serialize;

use super::counter_list::{counter_list, lists};
use crate::js::{max, min, or_zero, truthy};
use crate::knowledge::ARCH_BEATS;
use crate::{EngineError, Overrides, ParamValue, Reason};

pub(super) const TANKY: &[&str] = &["TANK", "VANGUARD", "WARDEN", "JUGGERNAUT"];

#[derive(Debug, Serialize)]
pub struct Verdict {
    pub score: f64,
    pub reasons: Vec<Reason>,
}

pub(super) fn sum_deltas(reasons: &[Reason]) -> f64 {
    reasons.iter().fold(0.0, |s, r| s + r.delta.map_or(0.0, or_zero))
}

fn beats(archetype: &str, other: &str) -> bool {
    ARCH_BEATS.iter().any(|(a, beaten)| *a == archetype && beaten.contains(&other))
}

fn archetype_edge(me: &Champion, enemy: &Champion) -> f64 {
    let mut edge = 0i32;
    for a in &me.archetypes {
        for b in &enemy.archetypes {
            edge += i32::from(beats(a, b)) - i32::from(beats(b, a));
        }
    }
    f64::from(edge.clamp(-2, 2))
}

pub(super) struct Pairing<'a> {
    pub(super) me: &'a Champion,
    pub(super) enemy: &'a Champion,
    reasons: Vec<Reason>,
}

impl Pairing<'_> {
    pub(super) fn add(&mut self, delta: f64, key: &str) {
        if truthy(delta) {
            self.reasons.push(Reason::new(delta, key));
        }
    }

    fn add_named(&mut self, delta: f64, key: &str) {
        let champ = ParamValue::from(self.enemy.id.as_str());
        self.reasons.push(Reason::with(delta, key, [("champ", champ)]));
    }

    fn known_counters(&mut self, overrides: Option<&Overrides>) -> Result<(), EngineError> {
        let against = counter_list(&self.enemy.id, overrides)?;
        if let Some(idx) = against.iter().position(|&c| c == Some(self.me.id.as_str())) {
            self.add_named(max(14.0, 24.0 - idx as f64 * 2.0), "reason.knownCounter");
        }
        if lists(&counter_list(&self.me.id, overrides)?, &self.enemy.id) {
            self.add_named(-18.0, "reason.counteredBy");
        }
        Ok(())
    }

    fn archetype_edges(&mut self) {
        let edge = archetype_edge(self.me, self.enemy);
        if edge > 0.0 {
            self.add(edge * 4.0, "reason.archetypeGood");
        }
        if edge < 0.0 {
            self.add(edge * 4.0, "reason.archetypeBad");
        }
    }

}

pub fn matchup(
    me: &Champion,
    enemy: &Champion,
    role: Option<&str>,
    overrides: Option<&Overrides>,
) -> Result<Verdict, EngineError> {
    let mut pairing = Pairing { me, enemy, reasons: Vec::new() };
    // The call order is the reason order, which breaks ties when counter-picks sort by delta.
    pairing.known_counters(overrides)?;
    pairing.archetype_edges();
    if role.is_none_or(|role| matches!(role, "" | "TOP" | "MIDDLE")) {
        pairing.lane_range();
    }
    pairing.ability_edges();
    pairing.against_burst();
    pairing.against_sustain();
    if matches!(role, Some("SUPPORT" | "BOTTOM")) {
        pairing.bot_lane_engage();
    }
    let reasons = pairing.reasons;
    Ok(Verdict { score: max(0.0, min(100.0, 50.0 + sum_deltas(&reasons))), reasons })
}
