//! What an item is worth next to the items already chosen or bought: stats and effects that
//! multiply each other and stats that stop paying off when stacked. Values are thousands of
//! gold, added to the item's own score.

use gamedata::Item;

use super::situational::{Reasons, SituationalReason};
use super::weights::weight;
use crate::attributes::ItemNumbers;
use crate::js::{min, or_zero, truthy};
use crate::ItemStyle;

fn sum(items: &[&Item], stat: &str) -> f64 {
    items.iter().fold(0.0, |s, i| s + or_zero(i.stat(stat)))
}

fn count(items: &[&Item], matches: impl Fn(&Item) -> bool) -> f64 {
    items.iter().filter(|i| matches(i)).count() as f64
}

// Yun Tal Wildarrows lists 0% crit and gains 25% from its passive.
fn crit_of(item: &Item) -> f64 {
    if !item.features.stats.contains_key("crit") {
        return 0.0;
    }
    let crit = item.stat("crit");
    if truthy(crit) { crit } else { 25.0 }
}

// Worth of multiplying the items already bought with at least `from` of a stat; `none` without any.
fn scaled(chosen: &[&Item], stat: &str, from: f64, per: f64, none: f64) -> f64 {
    let n = count(chosen, |i| i.stat(stat) >= from);
    if truthy(n) { per * min(4.0, n) } else { none }
}

fn add_crit(out: &mut Reasons, item: &Item, chosen: &[&Item]) {
    let crit = chosen.iter().fold(0.0, |total, i| total + crit_of(i));
    // Crit damage needs crit chance first; crit chance over 100% is wasted.
    if item.gives("critDmg") {
        out.add(if crit >= 50.0 { 1.2 } else if crit >= 25.0 { 0.3 } else { -0.8 }, "build.synCrit");
    } else if truthy(crit_of(item)) {
        out.add(if crit >= 100.0 { -1.2 } else { 0.3 * min(3.0, crit / 25.0) }, "build.synCrit");
    }
}

fn add_on_hit(out: &mut Reasons, item: &Item, chosen: &[&Item]) {
    let on_hits = count(chosen, |i| i.flag("onHitDamage"));
    // Applying on-hit effects twice is worth what there is to apply.
    if item.flag("onHitAmp") {
        out.add(0.3 * min(3.0, on_hits), "build.synOnHit");
    }
    if item.flag("onHitDamage") {
        out.add(0.6 * min(1.2, sum(chosen, "as") / 100.0), "build.synOnHit");
    } else if item.stat("as") >= 25.0 {
        out.add(0.25 * min(3.0, on_hits), "build.synOnHit");
    }
}

// Percentage penetration and multipliers scale the damage already bought.
fn add_damage_scaling(out: &mut Reasons, item: &Item, chosen: &[&Item], cls: ItemStyle) {
    let uses = |stat: &str| truthy(weight(cls, stat));
    if uses("ad") && item.stat("armorPen") >= 20.0 {
        out.add(scaled(chosen, "ad", 40.0, 0.3, -0.5), "build.synPen");
    }
    if uses("ap") && item.stat("magicPen") >= 20.0 {
        out.add(scaled(chosen, "ap", 60.0, 0.3, -0.5), "build.synPen");
    }
    if uses("ap") && item.flag("apMultiplier") {
        out.add(scaled(chosen, "ap", 60.0, 0.4, -0.6), "build.synAp");
    }
    if uses("lethality") && item.gives("lethality") {
        out.add(0.2 * min(3.0, count(chosen, |i| i.gives("lethality"))), "build.synLethality");
    }
}

// Diminishing returns.
fn add_capped(out: &mut Reasons, item: &Item, chosen: &[&Item]) {
    if item.gives("haste") && sum(chosen, "haste") >= 80.0 {
        out.add(-0.4, "build.synCapped");
    }
    if (item.gives("lifesteal") || item.gives("omnivamp")) && sum(chosen, "lifesteal") + sum(chosen, "omnivamp") >= 20.0 {
        out.add(-0.5, "build.synCapped");
    }
}

/// Reasons with a negative value are penalties; only the positive ones are shown to the player.
pub fn synergy(item: &Item, chosen: &[&Item], cls: ItemStyle) -> Vec<SituationalReason> {
    let mut out = Reasons::default();
    if weight(cls, "crit") >= 0.5 {
        add_crit(&mut out, item, chosen);
    }
    if truthy(weight(cls, "as")) {
        add_on_hit(&mut out, item, chosen);
    }
    add_damage_scaling(&mut out, item, chosen, cls);
    add_capped(&mut out, item, chosen);
    out.0
}

pub fn synergy_score(item: &Item, chosen: &[&Item], cls: ItemStyle) -> f64 {
    synergy(item, chosen, cls).iter().fold(0.0, |s, r| s + r.v)
}
