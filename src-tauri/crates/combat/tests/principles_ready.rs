//! Something with a cooldown much longer than the time between fights is worth less than the same
//! with a short one, in proportion.

mod common;

use combat::{
    Ability, Aim, DamageType, Effect, Event, Fighter, Formula, PacketEffect, Scene, Tuning,
};
use common::dummy::{instant_bolt, packet};
use common::{gain, hurt, melee, ranged};

/// Gives a fighter something with a cooldown.
type Give = fn(&mut Fighter, f64);

fn shot(f: &mut Fighter, cooldown: f64) {
    f.abilities.push(Ability {
        cooldown,
        range: 700.0,
        packets: vec![hurt(DamageType::Magic, 400.0)],
        ..Ability::default()
    });
}

fn heal(f: &mut Fighter, cooldown: f64) {
    f.abilities.push(Ability {
        cooldown,
        packets: vec![packet(PacketEffect::Heal, 400.0, Aim::Caster)],
        ..Ability::default()
    });
}

fn proc(f: &mut Fighter, cooldown: f64) {
    f.effects.push(Effect::Triggered {
        on: Event::Start,
        when: Vec::new(),
        does: Box::new(instant_bolt(400.0, cooldown)),
    });
}

fn revive(f: &mut Fighter, cooldown: f64) {
    f.effects.push(Effect::Revive {
        health_share: 0.5,
        delay: 4.0,
        cooldown,
    });
}

fn stasis(f: &mut Fighter, cooldown: f64) {
    f.effects.push(Effect::Stasis {
        below: 0.3,
        seconds: 2.5,
        cooldown,
    });
}

fn undying(f: &mut Fighter, cooldown: f64) {
    f.effects.push(Effect::Undying {
        seconds: 3.0,
        cooldown,
    });
}

fn lifeline(f: &mut Fighter, cooldown: f64) {
    f.effects.push(Effect::Lifeline {
        below: 0.3,
        shield: Formula::flat(400.0),
        heal: Formula::flat(0.0),
        seconds: 4.0,
        magic_only: false,
        cooldown,
    });
}

fn spell_shield(f: &mut Fighter, cooldown: f64) {
    f.effects.push(Effect::SpellShield { cooldown });
}

#[test]
fn a_long_cooldown_is_worth_as_much_less_as_it_is_seldom_ready() {
    let mine = [ranged(1500.0, 130.0, 1.0, 550.0), melee(2000.0, 90.0, 1.0)];
    let mut caster = ranged(1700.0, 60.0, 0.8, 550.0);
    shot(&mut caster, 6.0);
    let theirs = [caster, melee(2200.0, 110.0, 1.0)];
    let between = Tuning::default().between_fights;
    let given: [(&str, Give); 8] = [
        ("shot", shot),
        ("heal", heal),
        ("proc", proc),
        ("revive", revive),
        ("stasis", stasis),
        ("undying", undying),
        ("lifeline", lifeline),
        ("spell shield", spell_shield),
    ];
    for (name, give) in given {
        let worth = |cooldown| gain(Scene::TeamFight, &mine, &theirs, |f| give(f, cooldown));
        // Just back for each fight, and back for one in five, or a little into it. Being saved a
        // little counts for more than a fifth of being saved a lot.
        let (always, seldom) = (worth(between), worth(5.0 * between));
        assert!(always > 0.05, "{name}: {always:.2}");
        // A few hundredths of a second are no difference.
        let (least, most) = (0.1 * always - 0.03, 0.45 * always + 0.03);
        assert!(
            (least..most).contains(&seldom),
            "{name}: {always:.2} always there, {seldom:.2} one time in five"
        );
    }
}
