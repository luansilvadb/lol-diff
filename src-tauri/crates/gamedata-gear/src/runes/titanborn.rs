//! Titanborn: resistances that build up in combat, then a shockwave on the attacks.

use gamedata::gear::{Condition, Effect, GearStat, On, Trigger};
use gamedata::kit::{Control, ControlKind, HitKind, Scope};

use crate::calc::constant;
use crate::make::*;

pub fn titanborn(r: &Reader, out: &mut Out) -> Read<()> {
    let seconds = r.v("MaxStacks")?;
    let most = r.v("ResistPerc")? * seconds;
    let more = vec![multiply(GearStat::Armor, Scope::Total, most), multiply(GearStat::MagicResist, Scope::Total, most)];
    // One step a second up to all of them adds up, over a fight, to all of them from halfway.
    out.piece(r.name, Trigger::Always, On::Owner, more).when(Condition::InCombat(seconds / 2.0));
    out.review(format!("{}: the steps of a second are given together, halfway through them", r.name));

    let slowed = Effect::Control(Control {
        kind: ControlKind::Slow,
        duration: constant(r.v("MoveSpeedDuration")?),
        longest: None,
        strength: Some(r.calc("MoveSpeedMod")?),
        conditional: false,
    });
    let wave = vec![Effect::Adaptive(r.hit(HitKind::Magic, "TotalDamage")?), slowed];
    let piece = out.piece(r.name, Trigger::Attack, On::Area, wave);
    piece.when(Condition::InCombat(seconds)).cooldown(r.num("SlowCD")?).radius(r.v("SlowRadius")?);
    out.review(format!("{}: the shockwave also grows with the champion's size, by no figure in the record", r.name));
    Ok(())
}
