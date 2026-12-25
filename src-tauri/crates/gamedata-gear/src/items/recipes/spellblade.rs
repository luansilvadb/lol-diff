//! "Spellblade": the attack after an ability. Each item adds its own thing to it.

use gamedata::gear::{DamageFilter, On, Trigger};
use gamedata::kit::{BoostStat, HitKind};

use crate::make::*;

/// How long the empowered attack is kept where the item does not say: the game's usual window.
const KEPT: f64 = 10.0;

pub fn spellblade(r: &Reader, out: &mut Out) -> Read<()> {
    let cooldown = r.num("Cooldown")?;
    let window = r.opt("SpellBladeDuration").unwrap_or(KEPT);
    let trigger = Trigger::AttackAfterCast { window };
    // Lich Bane, Dusk and Dawn deal magic damage; the text says which.
    let kind = if r.text.contains("<magicDamage>") { HitKind::Magic } else { HitKind::Physical };
    let mut effects = vec![on_hit(r.hit(kind, "SpellbladeDamage")?)];
    if r.has("SheenASBuff") {
        effects.push(boost(BoostStat::AttackSpeed, r.num("SheenASBuff")?, Some(window)));
    }
    if r.has("SpellbladeHealing") {
        effects.push(on_hit(r.hit(HitKind::Heal, "SpellbladeHealing")?));
        effects.push(gamedata::gear::Effect::OnHitAgain { share: 1.0 });
    }
    if r.has("TotalManaRefund") {
        effects.push(gamedata::gear::Effect::Restore { mana: r.calc("TotalManaRefund")? });
    }
    out.piece(r.name, trigger, On::Target, effects).cooldown(cooldown.clone());

    if r.has("SlowFieldDuration") {
        let strength = r.split("SlowAmount", "RangedSlowAmount")?;
        let field = vec![slow(strength, r.v("SlowFieldDuration")?)];
        out.piece(r.name, trigger, On::Area, field).cooldown(cooldown.clone()).radius(r.v("AoERadius")?);
    }
    if r.has("MeleeDamageAmp") {
        let amount = r.split_num("MeleeDamageAmp", "RangedDamageAmp")?;
        let mark = vec![expose(amount, DamageFilter::All, Some(r.v("DebuffDuration")?))];
        out.piece(r.name, trigger, On::Target, mark).cooldown(cooldown);
    }
    Ok(())
}

pub fn quicken(r: &Reader, out: &mut Out) -> Read<()> {
    let speed = boost(BoostStat::FlatMoveSpeed, r.num("MoveSpeedBonus")?, Some(r.v("MSDuration")?));
    out.piece(r.name, Trigger::Attack, On::Owner, vec![speed]);
    Ok(())
}
