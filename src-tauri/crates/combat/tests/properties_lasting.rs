//! What lasts some seconds acts for that long, in a fight of any size and however long its steps
//! are. In a crowd most of it is over sooner than a step: it must still count for what it lasts,
//! and neither for nothing nor for the whole step.

mod common;

use combat::{
    Aim, BoostStat, Condition, Control, ControlKind, Counted, Crowd, DamageType, Effect, Event,
    Fighter, Hitters, PacketEffect, Resist, Slow, Tag,
};
use common::dummy::{dummy, flat, procs, with};
use common::lasting::{acts_as_long, by_key, casting, dealt, done, key, on_attacks, steady};
use common::profiles::shot;

#[test]
fn what_holds_someone_back() {
    use ControlKind::*;
    for kind in [Stun, Airborne, Disarm, Silence] {
        let (name, who) = (format!("{kind:?}"), (&steady(), &casting(0.0)));
        acts_as_long(&name, who, done, |mine, seconds| {
            key(mine, |key| key.controls = vec![Control { kind, seconds }]);
        });
    }
}

/// A target that walks out of what lands half a second after it is aimed.
#[test]
fn what_keeps_someone_from_dodging() {
    let mut shooter = steady();
    shooter.stats.base_attack_damage = 0.0;
    shooter.abilities = vec![shot(DamageType::True, 100.0, (0.0, 0.0), 1.0)];
    let aimed = &mut shooter.abilities[0];
    (aimed.cast_time, aimed.projectile_speed) = (0.0, 0.0);
    (aimed.lands_after, aimed.range) = (0.5, 5000.0);
    let mut quick = dummy();
    quick.stats.move_speed = 600.0;
    let who = (&shooter, &quick);
    let kind = ControlKind::Root;
    acts_as_long("root", who, dealt, |mine, seconds| {
        key(mine, |key| key.controls = vec![Control { kind, seconds }]);
    });
    let share = 0.6;
    acts_as_long("slow by a key", who, dealt, |mine, seconds| {
        key(mine, |key| key.slows = vec![Slow { share, seconds }]);
    });
    acts_as_long("slow on attacks", who, dealt, |mine, seconds| {
        mine.effects.push(Effect::SlowOnHit { share, seconds });
    });
}

#[test]
fn what_raises_or_cuts_a_stat() {
    let mut armored = dummy();
    armored.stats.armor = 100.0;
    let boost: fn(f64) -> PacketEffect = |seconds| PacketEffect::Boost {
        stat: BoostStat::AttackDamage,
        seconds,
    };
    let cut = |seconds| PacketEffect::Reduction {
        stat: Resist::Armor,
        seconds,
    };
    let strip = |seconds| PacketEffect::Strip {
        stat: Resist::Armor,
        seconds,
    };
    for (name, effect, amount, aim) in [
        ("boost", boost, 50.0, Aim::Caster),
        ("cut", cut, 0.4, Aim::Enemy),
        ("strip", strip, 30.0, Aim::Enemy),
    ] {
        let who = (&steady(), &armored);
        acts_as_long(name, who, dealt, |mine, seconds| {
            by_key(mine, effect(seconds), amount, aim);
        });
        let name = format!("{name} on attacks");
        acts_as_long(&name, who, dealt, |mine, seconds| {
            on_attacks(mine, effect(seconds), amount, aim);
        });
    }
}

fn reading(tag: Tag) -> Fighter {
    let (share, when) = (0.5, Condition::Tagged { tag });
    with(steady(), Effect::Amplify { share, when })
}

#[test]
fn marks_that_something_else_reads() {
    let tag = Tag::Poisoned;
    let who = (&reading(tag), &dummy());
    acts_as_long("tag", who, dealt, |mine, seconds| {
        by_key(mine, PacketEffect::Tag { tag, seconds }, 1.0, Aim::Enemy);
    });
    let (who, share) = ((&reading(Tag::Slowed), &dummy()), 0.3);
    acts_as_long("slowed", who, dealt, |mine, seconds| {
        key(mine, |key| key.slows = vec![Slow { share, seconds }]);
    });
    let who = (&casting(100.0), &dummy());
    acts_as_long("mark", who, dealt, |mine, seconds| {
        mine.effects.push(Effect::Mark {
            applied: Counted::ATTACKS,
            spent: Counted::ability(0),
            seconds,
            hits: flat(100.0),
            crowd: Crowd::default(),
        });
    });
}

/// Between one third hit and the first that counts towards the next.
#[test]
fn pauses_in_which_nothing_counts() {
    acts_as_long("pause", (&steady(), &dummy()), dealt, |mine, rest| {
        let third = Event::Nth {
            counted: Counted::ATTACKS,
            by: Hitters::Holder,
            every: 3,
            within: 0.0,
            rest,
        };
        *mine = procs(mine.clone(), third, 100.0, 0.0);
    });
}
