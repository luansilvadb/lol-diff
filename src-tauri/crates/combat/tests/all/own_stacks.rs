//! What speaks of stacks speaks of one's own: "at full" does not wait for another's, and "per
//! stack" does not count them.

use combat::{Bonus, Condition, Counted, DamageType, Effect, Event, Fighter, Formula, Stacks, Strike};

use crate::common::dummy::{dealt, gunner, near, procs};

fn count(max: f64) -> Effect {
    Effect::Stacks(Stacks {
        per_cast: 1.0,
        abilities: u16::MAX,
        max,
        each: Bonus::default(),
        ..Stacks::default()
    })
}

/// A gunner whose own two stacks arm a proc on every cast, beside what else counts for them.
fn armed(beside: Option<Effect>) -> Fighter {
    let mut fighter = gunner(1.0);
    fighter.effects.push(count(2.0));
    let on = Event::Counted(Counted::ability(0));
    let mut fighter = procs(fighter, on, 100.0, 0.0);
    if let Some(Effect::Triggered { when, .. }) = fighter.effects.last_mut() {
        when.push(Condition::StacksFull);
    }
    fighter.effects.extend(beside);
    fighter
}

#[test]
fn what_another_counts_does_not_keep_ones_own_from_being_full() {
    let alone = dealt(&armed(None));
    assert!(alone > dealt(&gunner(1.0)), "the proc never went off");
    // A rune that takes the whole fight and more to fill, poured after the champion's own.
    near(dealt(&armed(Some(count(1000.0)))), alone, 1.0e-9);
}

#[test]
fn damage_per_stack_does_not_count_what_gives_stats_of_its_own() {
    let counted = |beside: Option<Effect>| {
        let mut fighter = gunner(1.0);
        fighter.effects.push(count(100.0));
        let damage = Formula { per_stack: 10.0, ..Formula::default() };
        fighter.effects.push(Effect::OnHit(Strike { kind: DamageType::True, damage, crit: false }));
        fighter.effects.extend(beside);
        fighter
    };
    // A rune that gives its holder resistances by the stack is no part of the count.
    let rune = Effect::Stacks(Stacks {
        per_cast: 1.0,
        abilities: u16::MAX,
        max: 12.0,
        each: Bonus { armor: 1.0, ..Bonus::default() },
        ..Stacks::default()
    });
    near(dealt(&counted(Some(rune))), dealt(&counted(None)), 1.0e-9);
}
