//! Whom a protection goes to, and how much what goes off by itself weighs in who counts as strong.

mod common;

use combat::{Ability, Aim, AllyPick, Effect, Event, Fighter, PacketEffect, Rule, StateKind};
use common::dummy::{all_of, instant_bolt, packet, with};
use common::{body, melee, ranged};

/// Shields one ally for 150 every 3 s: less than is coming, or anyone would be a good pick. Its 5 s
/// are 3 of those that four people spend fighting.
fn guardian(pick: AllyPick) -> Fighter {
    let mut fighter = body(4000.0);
    fighter.stats.attack_range = 550.0;
    let shield = PacketEffect::Shield {
        seconds: 5.0,
        magic_only: false,
    };
    fighter.abilities = vec![Ability {
        cooldown: 3.0,
        range: 1000.0,
        packets: vec![packet(shield, 150.0, Aim::Ally(pick))],
        ..Ability::default()
    }];
    fighter
}

/// What the first of `mine` kept off its team: shields nobody hits run out and count for nothing.
fn kept(mine: &[Fighter], theirs: &[Fighter]) -> f64 {
    all_of(mine, theirs).mine[0].damage_prevented
}

/// `fighter`, unseen for the whole fight and so hardly ever hit.
fn unseen(fighter: Fighter) -> Fighter {
    let state = PacketEffect::State {
        kind: StateKind::Invisible,
        seconds: 60.0,
    };
    let does = Box::new(Ability {
        cooldown: 1000.0,
        packets: vec![packet(state, 0.0, Aim::Caster)],
        ..Ability::default()
    });
    let when = Vec::new();
    with(
        fighter,
        Effect::Triggered {
            on: Event::Start,
            when,
            does,
        },
    )
}

#[test]
fn the_strongest_in_danger_is_the_one_being_hit() {
    let safe = unseen(ranged(3000.0, 200.0, 1.0, 550.0));
    let exposed = melee(3000.0, 180.0, 1.0);
    let theirs = [melee(1.0e6, 100.0, 1.0)];
    let on = |pick| kept(&[guardian(pick), safe.clone(), exposed.clone()], &theirs);
    let strongest = on(AllyPick::Strongest);
    let in_danger = on(AllyPick::StrongestInDanger);
    assert!(
        in_danger > 1.15 * strongest,
        "strongest {strongest:.0}, in danger {in_danger:.0}"
    );
}

#[test]
fn the_neediest_may_be_the_caster() {
    let theirs = [ranged(1.0e6, 100.0, 1.0, 5000.0)];
    let healed = |pick| {
        let mut hurt = guardian(pick);
        hurt.abilities[0].packets[0] = packet(PacketEffect::Heal, 300.0, Aim::Ally(pick));
        hurt.stats.health = 1.0e4;
        hurt.current_health = Some(3.0e3);
        kept(&[hurt, ranged(1.0e4, 50.0, 1.0, 550.0)], &theirs)
    };
    // The ally only loses half of what the heals give, and the caster has room for all of it.
    let (ally, anyone) = (
        healed(AllyPick::Neediest),
        healed(AllyPick::NeediestOrCaster),
    );
    assert!(anyone > 1.4 * ally, "ally {ally:.0}, anyone {anyone:.0}");
}

#[test]
fn a_protection_for_one_ally_protects_one() {
    let theirs = [
        ranged(1.0e6, 100.0, 1.0, 5000.0),
        ranged(1.0e6, 100.0, 1.0, 5000.0),
    ];
    let taken_over = |of| {
        let within = 1.0e4;
        let rule = Rule::Redirect {
            share: 0.3,
            of,
            within,
        };
        let team = |holder: Fighter| {
            let strong = ranged(1.0e5, 200.0, 1.0, 550.0);
            let weak = ranged(1.0e5, 30.0, 1.0, 550.0);
            all_of(&[holder, strong, weak], &theirs).mine[0].damage_absorbed
        };
        let holder = ranged(1.0e6, 0.0, 0.0, 550.0);
        team(with(holder.clone(), Effect::Rule(rule))) - team(holder)
    };
    let (all, one) = (taken_over(AllyPick::All), taken_over(AllyPick::Strongest));
    assert!(one > 100.0, "{one:.0}");
    // The strongest draws the most attention, and still less than both together.
    assert!(one < 0.8 * all, "one {one:.0}, all {all:.0}");
}

#[test]
fn what_seldom_goes_off_makes_nobody_the_strongest() {
    let proc = |cooldown: f64| {
        with(
            melee(1.0e5, 100.0, 1.0),
            Effect::Triggered {
                on: Event::Hurt(combat::Against::All),
                when: Vec::new(),
                does: Box::new(instant_bolt(400.0, cooldown)),
            },
        )
    };
    // The other one is hardly hit, so what is kept off tells how much the one with the proc got.
    let steady = unseen(melee(1.0e5, 180.0, 1.0));
    let theirs = [melee(1.0e6, 100.0, 1.0)];
    let shielded = |cooldown| {
        let team = [
            guardian(AllyPick::Strongest),
            proc(cooldown),
            steady.clone(),
        ];
        kept(&team, &theirs)
    };
    let (often, seldom) = (shielded(1.0), shielded(600.0));
    assert!(often > 1.4 * seldom, "often {often:.0}, seldom {seldom:.0}");
}
