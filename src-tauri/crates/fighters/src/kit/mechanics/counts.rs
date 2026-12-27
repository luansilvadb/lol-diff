//! What a use of each key is worth where uses are counted, how far along a count comes to the fight,
//! and stacks that only some keys leave.

use combat::{Bonus, Counted, Effect, Rule, Stacks};
use gamedata::kit::{Kit, Slot, Trigger};

use crate::context::Ctx;
use crate::guess;
use crate::words;

fn is_of(trigger: &Trigger, slot: Slot) -> bool {
    matches!(trigger, Trigger::Cast(of) | Trigger::Hit(of) if *of == slot)
}

/// For a count of `every`: keys listed more than once leave as many each time, never more than one
/// whole round.
pub(super) fn worth(ctx: &Ctx, counted: &[Trigger], every: u16) -> Vec<Effect> {
    let casts = &ctx.who.casts;
    let any = words::counted(casts, counted).abilities;
    let all = counted.iter().any(|trigger| matches!(trigger, Trigger::AnyCast | Trigger::AbilityHit));
    let mut out = Vec::new();
    for slot in [Slot::Q, Slot::W, Slot::E, Slot::R] {
        let named = counted.iter().filter(|trigger| is_of(trigger, slot)).count();
        let keys = casts.of(slot) & any;
        let raw_times = named + usize::from(all && named > 0);
        let times = raw_times.min(usize::from(every.max(1)));
        let repeats = usize::from(counted.contains(&Trigger::AbilityHit))
            + counted.iter().filter(|trigger| **trigger == Trigger::Hit(slot)).count();
        if times > 1 {
            if repeats == raw_times {
                continue;
            }
            let of = (0..16u8).filter(|index| keys & (1 << index) != 0);
            out.extend(of.map(|ability| Effect::Rule(Rule::CountsTimes { ability, times: times as f64 })));
        }
    }
    out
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
