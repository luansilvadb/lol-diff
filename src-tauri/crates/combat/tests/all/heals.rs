//! Healing that follows the damage behind it: what each rule gives back, and to what it answers.

use combat::{
    simulate_explained, Ability, Aim, AllyPick, Bonus, Counted, DamageType, Delivery, Effect, Fighter,
    Formula, GivesBack, Heals, Packet, PacketEffect, Rule, Scene, Scope, Shape, Source, Stat,
    Strike, Term,
};

use crate::common::{bolt, dummy::dummy, melee, ranged};

/// What `source` of my first fighter gave back in health.
fn aid(mine: &[Fighter], theirs: &[Fighter], source: Source) -> f64 {
    let (_, parts) = match simulate_explained(Scene::TeamFight, mine, theirs) {
        Ok(found) => found,
        Err(error) => panic!("{error}"),
    };
    let wanted = parts
        .iter()
        .filter(|part| part.mine && part.fighter == 0 && part.source == source);
    wanted.map(|part| part.aid).sum()
}

/// One who lasts the whole of any of these fights.
fn me(keys: Vec<Ability>) -> Fighter {
    let mut fighter = melee(20_000.0, 100.0, 1.0);
    fighter.abilities = keys;
    fighter
}

fn foe() -> Fighter {
    melee(6000.0, 200.0, 0.8)
}

fn with_rule(mut fighter: Fighter, heals: Heals) -> Fighter {
    fighter.effects.push(Effect::Rule(Rule::Heals(heals)));
    fighter
}

#[test]
fn a_key_steals_life_by_its_share_of_it_and_only_with_physical_damage() {
    let stolen = |kind, share| {
        let mut key = bolt(kind, 300.0, 4.0, 600.0);
        key.life_steal = share;
        let mut mine = me(vec![key]);
        mine.stats.life_steal = 0.2;
        aid(&[mine], &[foe()], Source::Sustain)
    };
    let physical = DamageType::Physical;
    let [none, third, whole] = [0.0, 1.0 / 3.0, 1.0].map(|share| stolen(physical, share));
    assert!(whole > none + 50.0, "{none} {whole}");
    let share = (third - none) / (whole - none);
    assert!((share - 1.0 / 3.0).abs() < 0.01, "{share}");
    assert_eq!(stolen(DamageType::Magic, 1.0), stolen(DamageType::Magic, 0.0));
}

#[test]
fn a_heal_of_the_damage_of_the_next_attack_is_not_lost() {
    let mut key = bolt(DamageType::Physical, 200.0, 5.0, 600.0);
    key.packets[0].delivery = Delivery::NextAttacks { attacks: 1.0 };
    let dealt = Term {
        coef: 0.4,
        stat: Stat::DamageDealt,
        scope: Scope::Total,
        target: false,
        times: None,
    };
    key.packets.push(Packet {
        effect: PacketEffect::Heal,
        amount: Formula {
            terms: vec![dealt],
            ..Formula::default()
        },
        delivery: Delivery::Instant,
        aim: Aim::Caster,
        crit: false,
    });
    let healed = aid(&[me(vec![key])], &[foe()], Source::Ability(0));
    assert!(healed > 100.0, "{healed}");
}

#[test]
fn healing_of_the_abilities_alone_leaves_attacks_out() {
    let drained = |keys: Vec<Ability>| {
        let mine = with_rule(me(keys), Heals::Abilities { share: 0.5 });
        aid(&[mine], &[foe()], Source::Sustain)
    };
    assert_eq!(drained(Vec::new()), 0.0);
    let by_keys = drained(vec![bolt(DamageType::Magic, 300.0, 4.0, 600.0)]);
    assert!(by_keys > 100.0, "{by_keys}");
}

#[test]
fn stacks_heal_their_share_of_what_they_deal_while_held() {
    let held = Effect::Stored {
        counted: Counted::ATTACKS,
        max: 4,
        release: None,
        while_held: vec![Strike::new(DamageType::Magic, Formula::flat(30.0))],
        first: Vec::new(),
        each: Vec::new(),
        at_max: Bonus::default(),
    };
    let healed = |share| {
        let mut mine = me(Vec::new());
        mine.effects.push(held.clone());
        aid(&[with_rule(mine, Heals::Stacks { share })], &[foe()], Source::Sustain)
    };
    assert_eq!(healed(0.0), 0.0);
    assert!(healed(0.25) > 20.0, "{}", healed(0.25));
}

#[test]
fn a_heal_lasts_with_the_burn_and_grows_by_a_share_for_each_further_one() {
    let burnt = |further| {
        let mut key = bolt(DamageType::Magic, 100.0, 4.0, 600.0);
        key.shape = Shape::Area { targets: 3.0 };
        let heals = Heals::Burning {
            applied: Counted::ability(0),
            seconds: 3.0,
            each: Formula::flat(40.0),
            further,
        };
        let theirs = [foe(), foe(), foe()];
        aid(&[with_rule(me(vec![key]), heals)], &theirs, Source::Sustain)
    };
    let [one, some, all] = [0.0, 0.15, 1.0].map(burnt);
    assert!(one > 100.0 && all > 1.5 * one, "{one} {all}");
    let share = (some - one) / (all - one);
    assert!((share - 0.15).abs() < 0.01, "{share}");
}

#[test]
fn damage_taken_after_a_cast_comes_back_up_to_its_limit() {
    let given = |most, back| {
        let mut key = bolt(DamageType::Magic, 100.0, 6.0, 600.0);
        key.gives_back = Some(GivesBack {
            seconds: 2.0,
            first: 1.0,
            first_seconds: 1.0,
            share: 0.5,
            most,
            back,
        });
        aid(&[me(vec![key])], &[foe()], Source::Sustain)
    };
    let whole = given(0.0, 1.0);
    assert!(whole > 200.0, "{whole}");
    assert!(given(20.0, 1.0) < 0.5 * whole);
    let half = given(0.0, 0.5) / whole;
    assert!((half - 0.5).abs() < 0.02, "{half}");
}

/// Health paid as a key is pressed is a price, not damage taken: none of it comes back.
#[test]
fn what_a_key_costs_in_health_is_not_given_back() {
    let given = |foe: Fighter| {
        let mut key = bolt(DamageType::Magic, 100.0, 4.0, 600.0);
        key.gives_back = Some(GivesBack {
            seconds: 2.0,
            first: 1.0,
            first_seconds: 2.0,
            share: 1.0,
            most: 0.0,
            back: 1.0,
        });
        key.packets.push(Packet {
            effect: PacketEffect::Damage(DamageType::True),
            amount: Formula::flat(500.0),
            delivery: Delivery::Instant,
            aim: Aim::Caster,
            crit: false,
        });
        aid(&[me(vec![key])], &[foe], Source::Sustain)
    };
    let hurt = given(foe());
    let unhurt = given(dummy());
    assert!(hurt > 100.0, "{hurt}");
    assert_eq!(unhurt, 0.0);
}

/// The vow heals off the ally's damage and these rules off the holder's: neither passes the other.
#[test]
fn a_bond_heals_apart_from_the_heals_of_ones_own_damage() {
    let healed = |bond: bool, own: bool| {
        let mut holder = me(vec![bolt(DamageType::Magic, 300.0, 4.0, 600.0)]);
        if bond {
            holder.effects.push(Effect::Rule(Rule::AllyVamp {
                share: 0.5,
                of: AllyPick::Strongest,
                within: 1.0e4,
            }));
        }
        let holder = if own { with_rule(holder, Heals::Abilities { share: 0.5 }) } else { holder };
        let ally = ranged(1.0e5, 150.0, 1.0, 550.0);
        aid(&[holder, ally], &[foe()], Source::Sustain)
    };
    let (both, bond, own) = (healed(true, true), healed(true, false), healed(false, true));
    assert!(bond > 100.0 && own > 100.0, "{bond} {own}");
    assert!((both - bond - own).abs() < 0.01 * both, "{both} {bond} {own}");
}

/// Its uses are spread over many steps and fights in parts: each part keeps that part of the limit,
/// no more, and nothing of it is lost.
#[test]
fn part_of_a_use_keeps_that_part_of_the_limit() {
    let mut key = bolt(DamageType::Magic, 100.0, 6.0, 10_000.0);
    let kept = GivesBack { seconds: 1.0, first: 1.0, first_seconds: 1.0, share: 1.0, most: 20.0, back: 1.0 };
    key.gives_back = Some(kept);
    // It hurts from the first moment on, so that the limit is what holds back.
    let theirs = [ranged(6000.0, 200.0, 2.0, 5000.0)];
    let (outcome, parts) = simulate_explained(Scene::TeamFight, &[me(vec![key])], &theirs).expect("both stand");
    let own = parts.iter().filter(|part| part.mine && part.fighter == 0 && part.source == Source::Sustain);
    let (healed, casts): (f64, f64) = (own.map(|part| part.aid).sum(), outcome.mine[0].casts);
    assert!(healed <= 20.2 * casts && healed > 15.0 * casts, "{healed} of {casts} casts");
}
