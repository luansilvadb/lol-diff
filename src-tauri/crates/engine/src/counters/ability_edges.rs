//! The edges of a matchup that come from range, abilities and how the two champions fight.

use super::matchup::{Pairing, TANKY};
use crate::archetypes::has_archetype as has;
use crate::attributes::ChampionNumbers;
use crate::js::truthy;

impl Pairing<'_> {
    pub(super) fn lane_range(&mut self) {
        let (me, enemy) = (self.me, self.enemy);
        if is_ranged(me) && !is_ranged(enemy) {
            self.add(if enemy.rating("mobility") <= 1.0 { 9.0 } else { 5.0 }, "reason.rangeAdvantage");
        }
        if !is_ranged(me) && is_ranged(enemy) && me.rating("mobility") <= 1.0 {
            self.add(-5.0, "reason.rangeDisadvantage");
        }
    }

    // My abilities against how mobile and how tough the enemy is.
    pub(super) fn ability_edges(&mut self) {
        let (me, enemy) = (self.me, self.enemy);
        if enemy.rating("mobility") >= 3.0 && me.ability_trait("hardCC") >= 2.0 {
            self.add(6.0, "reason.ccVsMobile");
        }
        let pokes = me.ability_trait("longRange") >= 2.0 || has(me, &["ARTILLERY"]);
        if enemy.rating("mobility") <= 1.0 && pokes {
            self.add(5.0, "reason.pokeImmobile");
        }
        let tank = enemy.rating("toughness") >= 3.0 || has(enemy, TANKY);
        if tank && (truthy(me.ability_trait("percentHp")) || truthy(me.ability_trait("trueDamage"))) {
            self.add(7.0, "reason.percentVsTank");
        }
    }

    pub(super) fn against_burst(&mut self) {
        let me = self.me;
        if !has(self.enemy, &["ASSASSIN", "BURST"]) {
            return;
        }
        if me.rating("toughness") >= 3.0 {
            self.add(4.0, "reason.tankyVsBurst");
        }
        if truthy(me.ability_trait("untargetable")) {
            self.add(3.0, "reason.untargetable");
        }
        if me.rating("toughness") <= 1.0 && me.rating("mobility") <= 1.0 {
            self.add(-5.0, "reason.squishyVsAssassin");
        }
    }

    // Juggernauts and healers: enemies that win long fights unless kited or burst down.
    pub(super) fn against_sustain(&mut self) {
        let (me, enemy) = (self.me, self.enemy);
        let kites = is_ranged(me) || me.rating("mobility") >= 3.0;
        if has(enemy, &["JUGGERNAUT"]) && enemy.rating("mobility") <= 2.0 && kites {
            self.add(5.0, "reason.kiteJuggernaut");
        }
        if enemy.ability_trait("heal") >= 2.0 && me.rating("damage") >= 3.0 && has(me, &["ASSASSIN", "BURST"]) {
            self.add(3.0, "reason.burstVsHeal");
        }
    }

    pub(super) fn bot_lane_engage(&mut self) {
        let (me, enemy) = (self.me, self.enemy);
        if has(enemy, &["ENCHANTER"]) && has(me, &["CATCHER", "VANGUARD"]) {
            self.add(5.0, "reason.engageVsEnchanter");
        }
        let answers = me.ability_trait("hardCC") >= 2.0 || has(me, &["WARDEN"]);
        if has(enemy, &["CATCHER", "VANGUARD"]) && answers {
            self.add(3.0, "reason.counterEngage");
        }
    }
}

fn is_ranged(c: &gamedata::Champion) -> bool {
    c.attack_type == "RANGED"
}
