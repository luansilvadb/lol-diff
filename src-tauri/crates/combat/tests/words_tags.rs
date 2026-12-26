//! What one leaves on an enemy for another to make use of. A gunner does 100 a second with its
//! attacks and one bolt of 100 at once and then every so many seconds.

mod common;

use combat::{
    Ability, Aim, Condition, Control, ControlKind, Counted, Effect, Event, Fighter, Hitters,
    PacketEffect, Slow, Tag,
};
use common::dummy::{all_of, caster, dummy, gunner, instant_bolt, near, packet, stretch, turret};
use common::melee;

fn leaving(tag: Tag, seconds: f64, cooldown: f64) -> Fighter {
    let left = PacketEffect::Tag { tag, seconds };
    let mut fighter = caster(cooldown, vec![packet(left, 0.0, Aim::Enemy)]);
    fighter.stats.base_attack_damage = 0.0;
    fighter
}

/// Someone who holds or slows with a key, for all of its cooldown.
fn hindering(change: impl Fn(&mut Ability)) -> Fighter {
    let mut fighter = caster(5.0, Vec::new());
    fighter.stats.base_attack_damage = 0.0;
    change(&mut fighter.abilities[0]);
    fighter
}

fn holding(kind: ControlKind) -> Fighter {
    let seconds = 5.0 * stretch(3.0);
    hindering(|a| a.controls = vec![Control { kind, seconds }])
}

fn slowing() -> Fighter {
    let seconds = 5.0 * stretch(3.0);
    hindering(|a| {
        a.slows = vec![Slow {
            share: 0.3,
            seconds,
        }]
    })
}

fn exploiting(tag: Tag) -> Fighter {
    let mut fighter = turret();
    fighter.effects.push(Effect::Amplify {
        share: 1.0,
        when: Condition::Tagged { tag },
    });
    fighter
}

/// How much more than 100 each attack of the first does, the helper beside it, as a share.
fn more(tag: Tag, helper: &Fighter) -> f64 {
    let dealt = |mine: Fighter| {
        let team = [mine, helper.clone()];
        all_of(&team, &[dummy()]).mine[0].damage_dealt
    };
    dealt(exploiting(tag)) / dealt(turret()) - 1.0
}

#[test]
fn a_tag_of_an_ally_counts_as_much_as_ones_own() {
    let always = leaving(Tag::Poisoned, 60.0, 5.0);
    // All but the step in which it is put.
    assert!(more(Tag::Poisoned, &always) > 0.95);
    // Two of every ten seconds, and nothing at all of another tag.
    let seldom = leaving(Tag::Poisoned, 2.0 * stretch(3.0), 10.0 * stretch(3.0));
    let part = more(Tag::Poisoned, &seldom);
    assert!((0.12..=0.3).contains(&part), "{part:.3}");
    near(more(Tag::Mark(1), &always), 0.0, 1.0e-9);
    near(
        more(Tag::Mark(1), &leaving(Tag::Mark(2), 60.0, 5.0)),
        0.0,
        1.0e-9,
    );
}

#[test]
fn controls_and_slows_tag_by_themselves() {
    use ControlKind::{Airborne, Root, Stun};
    let expected = [
        (Tag::Airborne, [true, false, false, false]),
        (Tag::Stunned, [true, true, false, false]),
        (Tag::Rooted, [false, false, true, false]),
        (Tag::Immobilized, [true, true, true, false]),
        (Tag::Slowed, [false, false, false, true]),
        (Tag::Impaired, [true, true, true, true]),
    ];
    let helpers = [holding(Airborne), holding(Stun), holding(Root), slowing()];
    for (tag, counts) in expected {
        for (helper, counts) in helpers.iter().zip(counts) {
            let found = more(tag, helper);
            assert_eq!(found > 0.5, counts, "{tag:?}: {found:.2}");
            assert!(counts || found.abs() < 1.0e-9, "{tag:?}: {found:.2}");
        }
    }
}

/// Damage of a key that needs `tag`, with someone beside whoever has it.
fn needing(tag: Tag, helper: &Fighter) -> f64 {
    let mut mine = gunner(10.0);
    mine.stats.base_attack_damage = 0.0;
    mine.abilities[0].needs = Some(tag);
    all_of(&[mine, helper.clone()], &[dummy()]).mine[0].damage_dealt
}

#[test]
fn a_key_that_needs_a_tag_waits_for_it() {
    near(needing(Tag::Airborne, &turret()), 0.0, 1.0e-9);
    near(needing(Tag::Airborne, &slowing()), 0.0, 1.0e-9);
    // Always there: as often as its cooldown lets it.
    let mut free = gunner(10.0);
    free.stats.base_attack_damage = 0.0;
    let whole = all_of(&[free, turret()], &[dummy()]).mine[0].damage_dealt;
    let held = needing(Tag::Airborne, &holding(ControlKind::Airborne));
    assert!(
        (0.7 * whole..=1.01 * whole).contains(&held),
        "{held:.0} of {whole:.0}"
    );
}

#[test]
fn a_short_knock_up_is_enough_for_it() {
    // A second in the air, once in the fight: the key that waits for it comes out in most fights.
    let once = hindering(|a| {
        a.cooldown = 1000.0;
        a.controls = vec![Control {
            kind: ControlKind::Airborne,
            seconds: 1.0,
        }];
    });
    let done = needing(Tag::Airborne, &once);
    assert!((50.0..=110.0).contains(&done), "{done:.0}");
}

fn nth(by: Hitters, tag: Tag) -> Effect {
    Effect::Triggered {
        on: Event::Nth {
            counted: Counted::ATTACKS,
            by,
            every: 3,
            within: 0.0,
            rest: 0.0,
        },
        when: vec![Condition::Tagged { tag }],
        does: Box::new(instant_bolt(300.0, 0.0)),
    }
}

/// What the third hit on the marked adds, the ally as given.
fn thirds(by: Hitters, ally: &Fighter) -> f64 {
    let marked = leaving(Tag::Mark(9), 60.0, 5.0);
    let dealt = |mine: &Fighter| {
        let team = [mine.clone(), ally.clone()];
        all_of(&team, &[dummy()]).mine[0].damage_dealt
    };
    let mut full = marked.clone();
    full.effects.push(nth(by, Tag::Mark(9)));
    dealt(&full) - dealt(&marked)
}

#[test]
fn a_mark_is_filled_by_whoever_it_counts() {
    // Each attacks 30 times: a third of 30 or of 60, but for the first step or two.
    let mut close = melee(5000.0, 100.0, 1.0);
    close.stats.move_speed = 5000.0;
    near(thirds(Hitters::Holder, &turret()), 3000.0, 300.0);
    near(thirds(Hitters::Team, &turret()), 6000.0, 600.0);
    near(thirds(Hitters::MeleeTeam, &turret()), 3000.0, 300.0);
    near(thirds(Hitters::MeleeTeam, &close), 6000.0, 900.0);
}
