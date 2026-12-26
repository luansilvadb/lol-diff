//! Finding one thing in a sheet or in a fighter.

use std::sync::OnceLock;

use combat::{Ability, Condition, Delivery, Effect, Event, Fighter};
use gamedata::kit::Slot;

use super::read_kits;

/// The key of a champion as the sheet tells it, in the form it starts with.
pub fn key(champion: &str, slot: Slot) -> &'static gamedata::kit::Ability {
    static KITS: OnceLock<gamedata::Kits> = OnceLock::new();
    let kits = KITS.get_or_init(|| read_kits().1);
    let kit = kits.get(&gamedata::kit_key(champion)).unwrap_or_else(|| panic!("no sheet of {champion}"));
    let keys = kit.abilities.iter().find(|ability| ability.slot == slot && ability.form.is_none());
    keys.unwrap_or_else(|| panic!("{champion} has no {slot:?}"))
}

/// What the fighter does by itself, and when.
pub fn triggered(made: &Fighter) -> impl Iterator<Item = (&Event, &Vec<Condition>, &Ability)> {
    made.effects.iter().filter_map(|effect| match effect {
        Effect::Triggered { on, when, does } => Some((on, when, &**does)),
        _ => None,
    })
}

/// What lands by itself after the key at `place`, each with the seconds it waits.
pub fn later(made: &Fighter, place: usize) -> Vec<f64> {
    let after = triggered(made).filter(|(on, ..)| match on {
        Event::Cast(keys) => *keys == 1 << place,
        Event::Counted(counted) => !counted.attacks && counted.abilities == 1 << place,
        _ => false,
    });
    let waits = after.filter_map(|(_, _, does)| {
        // One that waits with nobody able to walk out of it is written as damage that takes its time.
        let over = does.packets.iter().find_map(|packet| match packet.delivery {
            Delivery::OverTime { seconds } => Some(seconds),
            _ => None,
        });
        over.or((does.lands_after > 0.0).then_some(does.lands_after))
    });
    waits.collect()
}
