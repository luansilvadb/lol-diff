//! How far along a count comes to the fight, and stacks that only some keys leave.

use combat::{Bonus, Counted, Effect, Rule, Stacks};
use gamedata::kit::{Kit, Slot, Trigger};

use crate::context::Ctx;
use crate::guess;
use crate::words;

fn is_of(trigger: &Trigger, slot: Slot) -> bool {
    matches!(trigger, Trigger::Cast(of) | Trigger::Hit(of) if *of == slot)
}

/// A count the champion comes to the fight with full, but for the fights that follow one in which it
/// was spent.
pub(super) fn ready(kit: &Kit, counted: Counted, every: u8) -> Option<Effect> {
    let comes = kit.abilities.iter().any(|sheet| sheet.slot == Slot::P && sheet.comes_counted);
    let already = f64::from(every) - 1.0 - (1.0 - guess::COMES_COUNTED);
    comes.then_some(Effect::Rule(Rule::ComesCounted { counted, already }))
}

/// Stacks the champion gains by what is counted, as many times as it is listed, all gone after
/// `seconds` without a new one.
pub(crate) fn stacking(ctx: &Ctx, counted: &[Trigger], max: f64, seconds: f64, each: Bonus) -> Effect {
    let events = words::counted(&ctx.who.casts, counted);
    let times = |wanted: &dyn Fn(&Trigger) -> bool| counted.iter().filter(|trigger| wanted(trigger)).count() as f64;
    let by_key = [Slot::Q, Slot::W, Slot::E, Slot::R].map(|slot| times(&|trigger| is_of(trigger, slot)));
    let hurt = counted.contains(&Trigger::Attacked);
    Effect::Stacks(Stacks {
        per_attack: times(&|trigger| *trigger == Trigger::Attack),
        per_cast: if events.abilities == 0 { 0.0 } else { by_key.into_iter().fold(1.0, f64::max) },
        abilities: events.abilities,
        per_second: if hurt { guess::HURT_STACKS_PER_SECOND } else { 0.0 },
        max,
        seconds,
        each,
        ..Stacks::default()
    })
}
