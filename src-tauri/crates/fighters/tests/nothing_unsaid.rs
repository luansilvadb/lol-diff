//! What a sheet says either reaches the fighter or is told: nothing is dropped in silence.

mod common;

use std::sync::Mutex;

use combat::{Counted, Effect, Event};
use common::{each, item, read_kits};
use fighters::{prepare, Person, Sheets};
use gamedata::kit::{Kit, Mechanic};
use gamedata::Champion;

/// Strong in every stat, so that what waits for one is reached.
const ITEMS: [&str; 5] =
    ["Infinity Edge", "Bloodthirster", "Rabadon's Deathcap", "Nashor's Tooth", "Guinsoo's Rageblade"];

/// With every count of the match past its last milestone.
fn late_in_a_match(champion: &Champion, kit: &Kit) -> Person {
    let count = |mechanic: &Mechanic| match mechanic {
        Mechanic::Counter { name, max, .. } if name != GOLD => Some((name.clone(), max.map_or(400.0, f64::from))),
        _ => None,
    };
    let counters = kit.mechanics.iter().filter_map(count).collect();
    Person { champion: champion.id.clone(), level: 18, minute: 35.0, counters, ..Default::default() }
}

/// Draven's count only pays gold, and nobody estimates it.
const GOLD: &str = "Adoration";

/// All that comes out of a sheet: the fighter and the notes, with and without friends.
fn made(champion: &Champion, kit: &Kit, who: &Person) -> String {
    let kits = [(gamedata::kit_key(&champion.id), kit.clone())].into_iter().collect();
    let gear = common::sheets().items().filter(|sheet| ITEMS.contains(&sheet.name.as_str())).cloned().collect();
    let gear = gamedata::gear::Gear { items: gear, ..Default::default() };
    let sheets = Sheets::new(std::slice::from_ref(champion), kits, gear);
    let held = ITEMS.map(item);
    let with = |alone: bool| {
        let who = Person { alone, ..who.clone() };
        prepare(&sheets, &who).map(|p| format!("{:?} {:?}", p.with(&held), p.left_out())).unwrap_or_default()
    };
    with(true) + &with(false)
}

/// What only makes a key wait longer than its own cooldown, which is often long enough; a count, which
/// the person brings; what belongs to a key that is told to be of no use there; and what renews
/// stacks, which the simulator never takes away.
fn may_change_nothing(kit: &gamedata::kit::Kit, mechanic: &Mechanic, whole: &str) -> bool {
    let stacks = |of: &Mechanic, slot: gamedata::kit::Slot| matches!(of, Mechanic::Stacking { counted, .. } if counted.contains(&gamedata::kit::Trigger::Cast(slot)));
    match mechanic {
        Mechanic::Extends { slot, .. } => kit.mechanics.iter().any(|of| stacks(of, *slot)),
        Mechanic::Gate { .. } | Mechanic::Charged { .. } | Mechanic::Counter { .. } => true,
        Mechanic::EnemyStasis { slot, .. } => {
            whole.contains(&format!("from: \"{slot:?}\", what: \"nothing a fight can use\""))
        }
        _ => false,
    }
}

/// A mechanic whose absence changes neither the fighter nor what is told of it was dropped.
#[test]
fn every_mechanic_changes_the_fighter_or_is_told() {
    let (champions, kits) = read_kits();
    let dropped = Mutex::new(Vec::new());
    each(&champions, |champion| {
        let Some(kit) = kits.get(&gamedata::kit_key(&champion.id)) else { return };
        let who = late_in_a_match(champion, kit);
        let whole = made(champion, kit, &who);
        for (n, mechanic) in kit.mechanics.iter().enumerate() {
            let mut without = kit.clone();
            without.mechanics.remove(n);
            if !may_change_nothing(kit, mechanic, &whole) && made(champion, &without, &who) == whole {
                dropped.lock().expect("no check panicked").push(format!("{}: {mechanic:?}", champion.id));
            }
        }
    });
    let mut dropped = dropped.into_inner().expect("no check panicked");
    dropped.sort();
    assert!(dropped.is_empty(), "{} dropped in silence:\n{}", dropped.len(), dropped.join("\n"));
}

/// Without its count, a champion fights as if the match had just begun.
#[test]
fn every_count_of_the_match_is_estimated() {
    let (champions, kits) = read_kits();
    for champion in &champions {
        let Some(kit) = kits.get(&gamedata::kit_key(&champion.id)) else { continue };
        let who = Person { champion: champion.id.clone(), level: 16, minute: 30.0, ..Default::default() };
        let Some(prepared) = prepare(common::sheets(), &who) else { continue };
        let unknown = |what: &str| prepared.left_out().iter().any(|left| left.what.contains(what));
        for mechanic in &kit.mechanics {
            if let Mechanic::Counter { name, .. } = mechanic {
                assert_eq!(unknown(&format!("how many {name} by now")), name == GOLD, "{}: {name}", champion.id);
            }
        }
    }
}

/// An effect set off by an ability the fighter does not have would never happen.
#[test]
fn nothing_waits_for_what_never_happens() {
    let empty = |counted: &Counted| !counted.attacks && counted.abilities == 0;
    let (champions, kits) = read_kits();
    let mut found = Vec::new();
    for champion in &champions {
        let Some(kit) = kits.get(&gamedata::kit_key(&champion.id)) else { continue };
        let who = late_in_a_match(champion, kit);
        let Some(prepared) = prepare(common::sheets(), &who) else { continue };
        for effect in prepared.with(&[]).effects {
            let never = match &effect {
                Effect::Triggered { on: Event::Cast(abilities), .. } => *abilities == 0,
                Effect::Triggered { on: Event::Counted(counted), .. }
                | Effect::EveryNth { counted, .. }
                | Effect::OnCooldown { counted, .. }
                | Effect::Stored { counted, .. }
                | Effect::Burn { applied: counted, .. } => empty(counted),
                Effect::Mark { applied, spent, .. } => empty(applied) || empty(spent),
                _ => false,
            };
            if never {
                found.push(format!("{}: {effect:?}", champion.id));
            }
        }
    }
    assert!(found.is_empty(), "{}", found.join("\n"));
}
