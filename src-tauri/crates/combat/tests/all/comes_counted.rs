//! Two rules that bring one count to the fight tell of the same uses.

use combat::{Counted, Crowd, DamageType, Effect, Fighter, Formula, Rule, Strike};

use crate::common::dummy::{dummy, gunner, near, versus};

/// What the count adds for a gunner who casts 6 times and whose every fifth cast deals 100 more.
fn added(already: &[f64]) -> f64 {
    let mut fighter = gunner(5.0);
    let counted = Counted::ability(0);
    let rules = already
        .iter()
        .map(|&already| Effect::Rule(Rule::ComesCounted { counted, already }));
    fighter.effects.extend(rules);
    fighter.effects.push(Effect::EveryNth {
        counted,
        every: 5,
        per_target: false,
        hits: vec![Strike::new(DamageType::True, Formula::flat(100.0))],
        per_stack: Vec::new(),
        crowd: Crowd::default(),
    });
    let dealt = |mine: &Fighter| versus(mine, &dummy()).mine[0].damage_dealt;
    dealt(&fighter) - dealt(&gunner(5.0))
}

#[test]
fn a_count_told_of_twice_starts_at_the_larger() {
    // After the first the count rises evenly, so what comes counted shows in the sum.
    near(added(&[4.0]), 200.0, 5.0);
    near(added(&[2.0]), 160.0, 5.0);
    near(added(&[4.0, 1.0]), added(&[4.0]), 1.0e-9);
    near(added(&[1.0, 4.0]), added(&[4.0]), 1.0e-9);
    // Not the sum, which would be four.
    near(added(&[2.0, 2.0]), added(&[2.0]), 1.0e-9);
}
