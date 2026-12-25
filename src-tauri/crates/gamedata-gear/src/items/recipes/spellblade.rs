//! "Spellblade": the attack after an ability. Each item adds its own thing to it.

use gamedata::gear::{DamageFilter, On, Trigger};
use gamedata::kit::{BoostStat, HitKind};

use crate::make::*;
use crate::written;

pub fn spellblade(r: &Reader, out: &mut Out) -> Read<()> {
    let cooldown = r.num("Cooldown")?;
    // Where the item does not say, the game's usual window.
    let window = r.opt("SpellBladeDuration").unwrap_or(written::SPELLBLADE_WINDOW.value);
    let trigger = Trigger::AttackAfterCast { window };
    // Lich Bane, Dusk and Dawn deal magic damage; the text says which.
    let kind = if r.text.contains("<magicDamage>") { HitKind::Magic } else { HitKind::Physical };
    let mut effects = vec![on_hit(r.hit(kind, "SpellbladeDamage")?)];
    // What the owner gets from the same attack.
    let mut own = Vec::new();
    if r.has("SheenASBuff") {
        // Held while the Spellblade is charged: from the cast to the empowered attack.
        let speed = boost(BoostStat::AttackSpeed, r.num("SheenASBuff")?, None);
        out.piece(r.name, Trigger::Cast, On::Owner, vec![for_attacks(1, Some(window), vec![speed])]);
    }
    if r.has("SpellbladeHealing") {
        own.push(on_hit(r.hit(HitKind::Heal, "SpellbladeHealing")?));
        effects.push(gamedata::gear::Effect::OnHitAgain { share: 1.0 });
    }
    if r.has("TotalManaRefund") {
        own.push(gamedata::gear::Effect::Restore { mana: r.calc("TotalManaRefund")? });
    }
    if r.has("MeleeDamageAmp") {
        // The mark goes on first: the empowered attack already gets it. A second owner's hit adds
        // to the damage and only starts the mark over, so each is a piece of its own.
        let amount = r.split_num("MeleeDamageAmp", "RangedDamageAmp")?;
        let mark = expose(amount, DamageFilter::All, Some(r.v("DebuffDuration")?));
        out.piece(r.name, trigger, On::Target, vec![mark]).cooldown(cooldown.clone()).one_at_a_time();
    }
    out.piece(r.name, trigger, On::Target, effects).cooldown(cooldown.clone());
    if !own.is_empty() {
        out.piece(r.name, trigger, On::Owner, own).cooldown(cooldown.clone());
    }

    if r.has("SlowFieldDuration") {
        let strength = r.split("SlowAmount", "RangedSlowAmount")?;
        let field = vec![slow(strength, r.v("SlowFieldDuration")?)];
        out.piece(r.name, trigger, On::Area, field).cooldown(cooldown).radius(r.v("AoERadius")?);
    }
    Ok(())
}

pub fn quicken(r: &Reader, out: &mut Out) -> Read<()> {
    let speed = boost(BoostStat::FlatMoveSpeed, r.num("MoveSpeedBonus")?, Some(r.v("MSDuration")?));
    out.piece(r.name, Trigger::Attack, On::Owner, vec![speed]);
    Ok(())
}
