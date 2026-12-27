//! Finding one thing in a sheet or in a fighter.

use std::sync::OnceLock;

use combat::{Ability, BoostStat, Condition, Delivery, Effect, Event, Fighter, PacketEffect};
use gamedata::kit::Slot;

use super::{on, read_kits};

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

/// What an ability gives back: to which keys, whether it is a share of what is left, and how much.
fn back(made: &Fighter, does: &Ability) -> Option<(u16, bool, f64)> {
    does.packets.iter().find_map(|packet| match packet.effect {
        PacketEffect::Refund { abilities, share } => Some((abilities, share, on(made, &packet.amount))),
        _ => None,
    })
}

pub fn given_back(made: &Fighter, when: impl Fn(&Event) -> bool) -> Vec<(u16, bool, f64)> {
    triggered(made).filter(|(on, ..)| when(on)).filter_map(|(_, _, does)| back(made, does)).collect()
}

/// The first bonus of that stat the fighter gives itself, with what sets it off and its seconds.
pub fn raised(made: &Fighter, wanted: BoostStat) -> Option<(Event, f64, f64)> {
    triggered(made).find_map(|(event, _, does)| {
        does.packets.iter().find_map(|packet| match packet.effect {
            PacketEffect::Boost { stat, seconds } if stat == wanted => {
                Some((*event, on(made, &packet.amount), seconds))
            }
            _ => None,
        })
    })
}
