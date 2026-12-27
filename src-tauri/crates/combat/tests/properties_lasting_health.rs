//! The same as in `properties_lasting`, for what keeps damage off, cuts healing, adds up or hurts by
//! the second.

mod common;

use combat::{
    simulate_with_steps, Aim, Bonus, Counted, DamageType, Delivery, Effect, Fighter, PacketEffect,
    Rule, Scene, Stacks, StateKind,
};
use common::dummy::{dummy, flat, near, with};
use common::lasting::{acts_as_long, by_key, casting, dealt, healed, kept, steady, taken, SECONDS};

#[test]
fn states_that_let_no_damage_through() {
    use StateKind::*;
    let mut mage = casting(100.0);
    mage.stats.base_attack_damage = 0.0;
    for (kind, foe) in [
        (Invulnerable, steady()),
        (Evasive, steady()),
        (Untargetable, steady()),
        (SpellShield, mage),
    ] {
        let name = format!("{kind:?}");
        acts_as_long(&name, (&steady(), &foe), taken, |mine, seconds| {
            by_key(
                mine,
                PacketEffect::State { kind, seconds },
                0.0,
                Aim::Caster,
            );
        });
    }
}

#[test]
fn shields_and_guards() {
    let who = (&steady(), &steady());
    let magic_only = false;
    // One that is soon used up and one that never is.
    for amount in [80.0, 400.0] {
        let name = format!("shield of {amount}");
        acts_as_long(&name, who, kept, |mine, seconds| {
            let shield = PacketEffect::Shield {
                seconds,
                magic_only,
            };
            by_key(mine, shield, amount, Aim::Caster);
        });
    }
    acts_as_long("guard", who, taken, |mine, seconds| {
        let guard = PacketEffect::Guard {
            hits: 2.0,
            seconds,
            at_most: 1.0,
        };
        by_key(mine, guard, 60.0, Aim::Caster);
    });
}

#[test]
fn what_cuts_healing() {
    let mut healer = dummy();
    healer.stats.health_per_5 = 300.0;
    healer.current_health = Some(5.0e5);
    let who = (&steady(), &healer);
    acts_as_long("wound on attacks", who, healed, |mine, seconds| {
        mine.effects.push(Effect::AntiHeal { seconds });
    });
    acts_as_long("wound by a key", who, healed, |mine, seconds| {
        by_key(mine, PacketEffect::Wound { seconds }, 0.0, Aim::Enemy);
    });
}

#[test]
fn what_adds_up() {
    let (each, per_attack, max) = (ten_more(), 1.0, 5.0);
    acts_as_long("stacks", (&steady(), &dummy()), dealt, |mine, seconds| {
        mine.effects.push(Effect::Stacks(Stacks {
            per_attack,
            max,
            seconds,
            each,
            ..Stacks::default()
        }));
    });
}

fn ten_more() -> Bonus {
    Bonus {
        attack_damage: 10.0,
        ..Bonus::default()
    }
}

#[test]
fn damage_that_comes_later() {
    let who = (&steady(), &dummy());
    let applied = Counted::ATTACKS;
    acts_as_long("burn", who, dealt, |mine, seconds| {
        let hits = flat(20.0);
        mine.effects.push(Effect::Burn {
            applied,
            seconds,
            hits,
        });
    });
    let later = |mine: &mut Fighter, delivery| {
        let hurt = PacketEffect::Damage(DamageType::True);
        by_key(mine, hurt, 100.0, Aim::Enemy);
        if let Some(key) = mine.abilities.last_mut() {
            key.packets[0].delivery = delivery;
        }
    };
    acts_as_long("over time", who, dealt, |mine, seconds| {
        later(mine, Delivery::OverTime { seconds });
    });
    acts_as_long("riding attacks", who, dealt, |mine, seconds| {
        later(mine, Delivery::OnAttacks { seconds });
    });
    acts_as_long("on its way", who, dealt, |mine, seconds| {
        later(mine, Delivery::Instant);
        if let Some(key) = mine.abilities.last_mut() {
            key.lands_after = seconds;
        }
    });
}

/// Whenever the fight ends, someone still owes what came in half of the seconds it has to pay.
#[test]
fn damage_that_is_put_off() {
    let share = 0.3;
    for (size, seconds) in [1, 3, 5].iter().flat_map(|&n| SECONDS.map(|s| (n, s))) {
        for steps in [1.0, 0.05] {
            let lost = |first: Fighter| {
                let mut mine = vec![steady(); size];
                mine[0] = first;
                let theirs = vec![steady(); size];
                let fight = simulate_with_steps(Scene::TeamFight, &mine, &theirs, steps);
                taken(&fight.unwrap_or_else(|error| panic!("{error}")))
            };
            let defer = Effect::Rule(Rule::Defer { share, seconds });
            let owed = share * 100.0 * seconds / 2.0;
            let kept = lost(steady()) - lost(with(steady(), defer));
            near(kept, owed, 0.07 * owed);
        }
    }
}
