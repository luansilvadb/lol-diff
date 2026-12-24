//! What the enemy threats add to or take from an item's value for an item style. Each reason has
//! the translation key shown to the player; the order they are added in decides ties when sorted.

use gamedata::Item;
use serde::Serialize;

use super::item_effects::effect_scale;
use super::weights::weight;
use crate::attributes::ItemNumbers;
use crate::js::{min, or_zero, truthy};
use crate::types::params_of;
use crate::{Defence, ItemStyle, Params, Threats};

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct SituationalReason {
    pub v: f64,
    pub key: &'static str,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub params: Option<Params>,
}

/// Records reasons; one worth nothing is left out.
#[derive(Default)]
pub(super) struct Reasons(pub(super) Vec<SituationalReason>);

impl Reasons {
    pub(super) fn add(&mut self, v: f64, key: &'static str) {
        self.push(v, key, None);
    }

    // With the enemy number that explains the reason.
    fn explain(&mut self, v: f64, key: &'static str, name: &str, number: f64) {
        self.push(v, key, Some(params_of([(name, number.into())])));
    }

    fn push(&mut self, v: f64, key: &'static str, params: Option<Params>) {
        if truthy(v) {
            self.0.push(SituationalReason { v, key, params });
        }
    }
}

fn is_squishy(cls: ItemStyle) -> bool {
    use ItemStyle as S;
    !matches!(cls, S::Tank | S::SupportTank | S::Bruiser | S::ApBruiser)
}

// How far `x` is over `from`, in steps, up to 3; a sliver over is not a reason yet.
fn over(x: f64, from: f64, step: f64) -> f64 {
    let v = min(3.0, (x - from) / step);
    if v >= 0.25 { v } else { 0.0 }
}

// An ally's Grievous Wounds already covers most of the healing.
fn add_grievous(out: &mut Reasons, item: &Item, t: &Threats) {
    if item.flag("grievous") && t.healing >= 0.3 {
        let covered = if t.ally_grievous == Some(true) { 0.4 } else { 1.0 };
        out.add((3.0 * t.healing + 1.0) * covered, "build.grievous");
    }
}

// In a match the enemies' real stats decide which penetration pays off.
fn add_against_defence(out: &mut Reasons, item: &Item, cls: ItemStyle, d: Defence) {
    // Penetration from a passive counts too (Terminus), and so does reducing the resistance.
    let pen = truthy(item.value("penPct"));
    if truthy(weight(cls, "ad")) && (item.gives("armorPen") || item.flag("armorShred") || pen) {
        out.explain(over(d.armor, 90.0, 30.0), "build.penVsArmor", "armor", d.armor);
    }
    if truthy(weight(cls, "ap")) && (item.gives("magicPen") || item.flag("mrShred") || pen) {
        out.explain(over(d.mr, 55.0, 20.0), "build.penVsMr", "mr", d.mr);
    }
    if item.flag("maxHpDamage") {
        out.explain(over(d.hp, 2400.0, 500.0) * effect_scale(item, "maxHpDamage"), "build.vsHealth", "hp", d.hp);
    }
}

// Without live stats, as in champion select, the share of tanks decides.
fn add_penetration(out: &mut Reasons, item: &Item, cls: ItemStyle, t: &Threats) {
    use ItemStyle as S;
    if matches!(cls, S::Enchanter | S::SupportTank | S::Tank) {
        return;
    }
    if let Some(defence) = t.defence {
        add_against_defence(out, item, cls, defence);
        return;
    }
    let pierces = item.gives("armorPen")
        || item.gives("magicPen")
        || ["maxHpDamage", "armorShred", "mrShred"].iter().any(|flag| item.flag(flag));
    if pierces && t.tanks >= 0.35 {
        out.add(2.5 * t.tanks, "build.penVsTanks");
    }
}

// Resistances lose value against enemies who bought penetration.
fn add_resistances(out: &mut Reasons, item: &Item, cls: ItemStyle, t: &Threats) {
    let value = |share: f64, pen: f64| 2.0 * share * (if is_squishy(cls) { 0.7 } else { 1.0 }) * (1.0 - 0.4 * pen);
    if item.gives("armor") && t.ad >= 0.6 {
        out.add(value(t.ad, t.pen.map_or(0.0, |p| p.armor)), "build.armor");
    }
    if item.gives("mr") && t.ap >= 0.5 {
        out.add(value(t.ap, t.pen.map_or(0.0, |p| p.magic)), "build.mr");
    }
}

// Healing is cut by the enemies' Grievous Wounds.
fn add_healing_cut(out: &mut Reasons, item: &Item, t: &Threats) {
    let anti_heal = t.anti_heal.map_or(0.0, or_zero);
    if (item.gives("lifesteal") || item.gives("omnivamp") || item.flag("healSelf")) && anti_heal >= 0.4 {
        out.add(-1.5 * anti_heal, "build.healingCut");
    }
}

fn add_burst_answers(out: &mut Reasons, item: &Item, cls: ItemStyle, t: &Threats) {
    let burst = t.burst_ad + t.burst_ap;
    if item.flag("stasis") && burst >= 0.25 {
        out.add(2.5, "build.stasis");
    }
    if (item.flag("revive") || item.flag("lifeline")) && burst >= 0.25 && is_squishy(cls) {
        out.add(2.0, "build.surviveBurst");
    }
}

// Effects that each answer one particular threat.
fn add_counters(out: &mut Reasons, item: &Item, t: &Threats) {
    if item.flag("spellshield") && t.ap >= 0.5 {
        out.add(1.5, "build.spellshield");
    }
    if (item.flag("cleanse") || item.gives("tenacity")) && t.cc >= 1.6 {
        out.add(2.0, "build.cleanse");
    }
    let anti_auto = ["antiAttackSpeed", "blockAttacks", "thorns", "antiCrit"].iter().any(|flag| item.flag(flag));
    if anti_auto && t.auto_attack >= 0.4 {
        out.add(2.0 * t.auto_attack + 0.5, "build.antiAuto");
    }
    if item.flag("antiShield") && t.shields >= 0.3 {
        out.add(2.0, "build.antiShield");
    }
}

pub fn situational(item: &Item, cls: ItemStyle, t: &Threats) -> Vec<SituationalReason> {
    let mut out = Reasons::default();
    add_grievous(&mut out, item, t);
    add_penetration(&mut out, item, cls, t);
    add_resistances(&mut out, item, cls, t);
    add_healing_cut(&mut out, item, t);
    add_burst_answers(&mut out, item, cls, t);
    add_counters(&mut out, item, t);
    out.0
}
