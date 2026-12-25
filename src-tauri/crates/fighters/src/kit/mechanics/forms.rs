//! Weapons that come back, helpers that strike, and keys that change the others for a while.

use combat::Effect;
use gamedata::kit::{Hit, Kit, Mechanic, Timing, Trigger, When};

use crate::context::Ctx;
use crate::formula::number;
use crate::guess;
use crate::kit::{hits, slot_seconds};
use crate::words;

pub(super) fn effects(ctx: &Ctx, kit: &Kit, mechanic: &Mechanic, rank: u8) -> Vec<Effect> {
    let casts = &ctx.who.casts;
    match mechanic {
        Mechanic::Boomerang { slot, held, flight_seconds } => {
            let Some(ability) = casts.index(*slot) else { return Vec::new() };
            let sheet = kit.abilities.iter().find(|a| a.slot == *slot && a.form.is_none());
            // The attacks it changes are what each weapon thrown does.
            let thrown: Vec<Hit> = sheet.iter().flat_map(|a| &a.hits).filter(|hit| on_attacks(hit)).cloned().collect();
            let hits = hits::strikes(ctx, &thrown, rank, 1.0);
            vec![Effect::Armed { ability, held: *held, flight_seconds: *flight_seconds, hits }]
        }
        Mechanic::Proxy { slot, max, seconds, hits: dealt, replaces_attacks, further, .. } => {
            // The ones after the first may hurt the same target less.
            let units = f64::from((*max).max(1));
            let share = further.map_or(1.0, |further| (1.0 + further * (units - 1.0)) / units);
            vec![Effect::Proxy {
                ability: casts.index(*slot),
                max: *max,
                seconds: seconds.unwrap_or(guess::WHOLE_FIGHT),
                hits: hits::strikes(ctx, dealt, rank, share),
                replaces_attacks: *replaces_attacks,
            }]
        }
        Mechanic::Echo { slot, copied, seconds, hits: dealt } => {
            let copied = copied.iter().fold(0, |mask, slot| mask | casts.of(*slot));
            let Some(ability) = casts.index(*slot) else { return Vec::new() };
            vec![Effect::Echo { ability, copied, seconds: *seconds, hits: hits::strikes(ctx, dealt, rank, 1.0) }]
        }
        // On attacks it is part of the key; on casts it repeats them.
        Mechanic::During { slot, seconds, on, hits: dealt, .. } => {
            let events = words::counted(casts, on);
            let (Some(ability), false) = (casts.index(*slot), dealt.is_empty()) else { return Vec::new() };
            if events.abilities == 0 {
                return Vec::new();
            }
            let given = seconds.as_ref().map(|given| number(ctx, given, rank));
            let seconds = given.or(slot_seconds(ctx, kit, *slot)).unwrap_or(guess::LASTING_SECONDS);
            let hits = hits::strikes(ctx, dealt, rank, 1.0);
            vec![Effect::Echo { ability, copied: events.abilities, seconds, hits }]
        }
        Mechanic::Reset { applied, reset, .. } => {
            let Some(reset) = casts.index(*reset) else { return Vec::new() };
            let by = applied.iter().filter_map(|trigger| match trigger {
                Trigger::Cast(slot) | Trigger::Hit(slot) => casts.index(*slot),
                _ => None,
            });
            by.map(|by| Effect::Reset { by, reset }).collect()
        }
        _ => Vec::new(),
    }
}

pub(crate) fn on_attacks(hit: &Hit) -> bool {
    hit.when == When::Always && matches!(hit.timing, Timing::NextAttack | Timing::PerAttack)
}
