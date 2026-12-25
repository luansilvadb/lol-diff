//! How each summoner spell works, by the game's alias.

use gamedata::gear::{DamageFilter, Effect, GearStat, On, Piece, Trigger, UtilityKind};
use gamedata::kit::{BoostStat, Dash, Factor, HitKind};

use crate::make::*;

pub const TELEPORT: &str = "SummonerTeleport";
pub const UPGRADED_TELEPORT: &str = "Shared/Spells/S12_SummonerTeleportUpgrade";

// Every summoner spell is pressed by the player.
fn press<'o>(r: &Reader, out: &'o mut Out, on: On, effects: Vec<Effect>) -> &'o mut Piece {
    out.piece(r.name, Trigger::Active, on, effects).active()
}

fn barrier(r: &Reader, out: &mut Out) -> Read<()> {
    let amount = r.hit(HitKind::Shield, "ShieldStrength")?;
    let lasting = shield(amount, DamageFilter::All, Some(r.v("ShieldDuration")?));
    press(r, out, On::Owner, vec![lasting]);
    Ok(())
}

fn cleanse(r: &Reader, out: &mut Out) -> Read<()> {
    let free = Effect::Cleanse { suppression: false, airborne: false };
    let steady = grant(GearStat::Tenacity, r.num("TenacityValue")?, Some(r.v("TenacityDuration")?));
    press(r, out, On::Owner, vec![free, steady]);
    Ok(())
}

fn ignite(r: &Reader, out: &mut Out) -> Read<()> {
    let lasts = r.v("DotDuration")?;
    let burn = over(r.hit(HitKind::True, "TooltipTrueDamageCalculation")?, lasts);
    let wounds = grievous(r.v("GrievousAmount")?, lasts);
    // A second one on the same champion only starts the first over; so does a second Exhaust.
    press(r, out, On::Target, vec![burn, wounds]).one_at_a_time();
    Ok(())
}

fn exhaust(r: &Reader, out: &mut Out) -> Read<()> {
    let lasts = r.v("DebuffDuration")?;
    // Both written in percent.
    let slowed = slow(r.v("Slow")? / 100.0, lasts);
    let less = crate::calc::constant(r.v("DamageReduction")? / 100.0);
    let weak = Effect::Weaken { amount: less, seconds: Some(lasts) };
    press(r, out, On::Target, vec![slowed, weak]).one_at_a_time();
    out.review(format!("{}: true damage is not reduced", r.name));
    Ok(())
}

fn flash(r: &Reader, out: &mut Out) -> Read<()> {
    let distance = r.effect(1)?;
    press(r, out, On::Owner, vec![Effect::Dash(Dash { distance: Some(distance), blink: true })]);
    Ok(())
}

fn ghost(r: &Reader, out: &mut Out) -> Read<()> {
    let lasts = Some(r.v("Duration")?);
    let speed = boost(BoostStat::MoveSpeed, r.calc("MoveSpeedMod")?, lasts);
    press(r, out, On::Owner, vec![speed]);
    Ok(())
}

fn heal(r: &Reader, out: &mut Out) -> Read<()> {
    let amount = damage(r.hit(HitKind::Heal, "TotalHeal")?);
    let share = r.num("MoveSpeed")?;
    let lasts = Some(r.v("MoveSpeedDuration")?);
    let speed = boost(BoostStat::MoveSpeed, share, lasts);
    let reach = r.v("AllyRange")?;
    // Whoever was healed by one lately gets less of the next, not less speed.
    let (again, left) = (r.v("DebuffDuration")?, 1.0 - r.v("StackingHealDebuff")?);
    press(r, out, On::OwnerAndAlly, vec![amount]).radius(reach).less_after(again, left);
    press(r, out, On::OwnerAndAlly, vec![speed]).radius(reach);
    Ok(())
}

fn smite(r: &Reader, out: &mut Out) -> Read<()> {
    for stage in ["SmiteBaseDamage", "SmiteUpgradedDamage", "Smite2ndUpgradedDamage"] {
        out.utility(UtilityKind::Jungle, r.name, Some(r.num(stage)?));
    }
    let burst = damage(hit(HitKind::True, r.num("FirstPVPDamage")?, "FirstPVPDamage"));
    let slowed = slow(r.v("SmiteSlowAmount")?, r.v("SmiteSlowDuration")?);
    press(r, out, On::Target, vec![burst, slowed]);
    out.review(format!("{}: champions can only be targeted once the jungle pet has grown", r.name));
    Ok(())
}

// Teleport does nothing in a fight already joined: it is all about arriving.
fn teleport(r: &Reader, out: &mut Out) -> Read<()> {
    out.utility(UtilityKind::Mobility, r.name, Some(r.num("ChannelDuration")?));
    let mut later = r.calc("UpgradedCooldown")?;
    // The record takes off a count of the top lane quest, which no sheet keeps.
    later.terms.retain(|term| !term.factors.iter().any(|factor| matches!(factor, Factor::Stacks(_))));
    out.utility(UtilityKind::Mobility, "Unleashed Teleport", Some(later));
    out.unresolved(r.name, "the top lane quest shortens Unleashed Teleport further, by a count not kept here");
    let minute = r.v("UpgradeMinute")?;
    out.review(format!("{}: after {minute} min it turns into Unleashed Teleport", r.name));
    Ok(())
}

pub fn recipe(key: &str) -> Option<Recipe> {
    Some(match key {
        "SummonerBarrier" => barrier,
        "SummonerBoost" => cleanse,
        "SummonerDot" => ignite,
        "SummonerExhaust" => exhaust,
        "SummonerFlash" => flash,
        "SummonerHaste" => ghost,
        "SummonerHeal" => heal,
        "SummonerSmite" => smite,
        TELEPORT => teleport,
        _ => return None,
    })
}
