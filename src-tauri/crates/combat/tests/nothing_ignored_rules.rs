//! Every rule, damage filter, kind of reduction and control changes some fight.

mod common;

use combat::{
    Against, Control, ControlKind, Counted, Crowd, DamageType, Effect, Fighter, Filter, Formula,
    Rule, Strike,
};
use common::coverage::{
    all_matter, attacks_and_casts, duel, in_cast, kite, mine, pairs, Case, Proof,
};
use common::dummy::{flat, packet};

fn prepared(ready: impl Fn(&mut Fighter)) -> Case {
    let mut case = duel();
    ready(&mut case.0[0]);
    case
}

/// My abilities free, so that only their cooldowns hold them back.
fn free() -> Case {
    prepared(|f| f.abilities.iter_mut().for_each(|a| a.mana_cost = 0.0))
}

/// Life stolen faster than a foe that starts weak takes it, so that healing goes to waste before
/// the fight turns deadly.
fn sated() -> Case {
    let mut case = prepared(|f| {
        f.stats.life_steal = 1.0;
        f.stats.attack_range = 600.0;
    });
    case.1[0].abilities.clear();
    case.1[0].effects.push(Effect::Amplify {
        share: 8.0,
        when: combat::Condition::AfterSeconds(10.0),
    });
    case
}

/// The first ability counts on each enemy.
fn counting_each() -> Case {
    prepared(|f| {
        f.effects.push(Effect::EveryNth {
            counted: Counted::ability(0),
            every: 3,
            per_target: true,
            hits: flat(100.0),
            per_stack: Vec::new(),
            crowd: Crowd::default(),
        })
    })
}

/// Every fifth attack or ability hurts a lot more.
fn counting_all() -> Case {
    prepared(|f| {
        f.effects.push(Effect::EveryNth {
            counted: attacks_and_casts(),
            every: 5,
            per_target: false,
            hits: flat(300.0),
            per_stack: Vec::new(),
            crowd: Default::default(),
        })
    })
}

/// One more ability, last in line, that stuns; and the mask of it.
fn holding() -> (Case, u16) {
    let case = prepared(|f| {
        let mut stun = f.abilities[0].clone();
        stun.controls = vec![Control { kind: ControlKind::Stun, seconds: 2.0 }];
        f.abilities.push(stun);
    });
    let mask = 1 << (case.0[0].abilities.len() - 1);
    (case, mask)
}

fn given(name: &str, base: &Case, rule: Rule) -> Proof {
    mine(name, base, |f| f.effects.push(Effect::Rule(rule.clone())))
}

#[test]
fn every_rule_matters() {
    let on_hitting = prepared(|f| {
        f.effects.push(Effect::OnHit(Strike::new(DamageType::True, Formula::flat(60.0))))
    });
    let hits = common::dummy::flat(100.0);
    let again = Rule::PastDeath { seconds: 5.0, casts: true, attacks: true, hits, attack_speed: None };
    let dying = || {
        let mut case = duel();
        case.0[0].current_health = Some(900.0);
        case
    };
    let (stunning, stun) = holding();
    let cases = variants!(Rule:
        Quiet => (Rule::Quiet { by: 0, quieted: stun, seconds: 60.0 }, stunning),
        Haste => (Rule::Haste { abilities: 0b11, haste: 150.0 }, free()),
        Tempo => (Rule::Tempo { abilities: 0b11, per_bonus: 2.0, at_most: 0.6 }, free()),
        Empower => (Rule::Empower { share: 0.3, of: Filter::Attacks }, duel()),
        OnHitAgain => (Rule::OnHitAgain { share: 0.5 }, on_hitting),
        Block => (Rule::Block { flat: Formula::flat(40.0), at_most: 0.5 }, duel()),
        Defer => (Rule::Defer { share: 0.5, seconds: 5.0 }, duel()),
        Redirect => (Rule::Redirect { share: 0.6, of: combat::AllyPick::All, within: 1.0e4 }, pairs()),
        AllyVamp => (Rule::AllyVamp { share: 0.5, of: combat::AllyPick::Strongest, within: 1.0e4 }, pairs()),
        Overheal => (Rule::Overheal { cap: Formula::flat(600.0) }, sated()),
        HitsMore => (Rule::HitsMore { abilities: 0b1, hits: 3.0 }, counting_each()),
        Heals => (Rule::Heals(combat::Heals::Abilities { share: 0.5 }), duel()),
        ComesCounted => (Rule::ComesCounted { counted: attacks_and_casts(), already: 4.0 }, counting_all()),
        CountsTimes => (Rule::CountsTimes { ability: 0, times: 3.0 }, counting_all()),
        AttacksCount => (Rule::AttacksCount { counted: attacks_and_casts(), share: 0.2 }, counting_all()),
        Hatch => (Rule::Hatch { health_share: 0.4, delay: 2.0, cooldown: 0.0 }, dying()),
        PastDeath => (again.clone(), dying()),
    );
    let proofs: Vec<Proof> = cases
        .into_iter()
        .map(|(name, (rule, base))| given(&name, &base, rule))
        .collect();
    all_matter(&proofs);
}

#[test]
fn every_filter_of_empower_matters() {
    let filters = variants!(Filter:
        Physical => Filter::Physical,
        Magic => Filter::Magic,
        MagicAndTrue => Filter::MagicAndTrue,
        Attacks => Filter::Attacks,
        Abilities => Filter::Abilities,
        Of => Filter::Of(0b1),
        Crits => Filter::Crits,
    );
    let proofs: Vec<Proof> = filters
        .into_iter()
        .map(|(name, of)| given(&name, &duel(), Rule::Empower { share: 0.4, of }))
        .collect();
    all_matter(&proofs);
}

#[test]
fn every_kind_of_reduction_matters() {
    // The foe has physical attacks and critical ones, a magic bolt and true damage.
    let mut base = duel();
    base.1[0].stats.crit_chance = 0.4;
    let against = variants!(Against:
        All => Against::All,
        Attacks => Against::Attacks,
        Criticals => Against::Criticals,
        Physical => Against::Physical,
        Magic => Against::Magic,
        MagicAndTrue => Against::MagicAndTrue,
        Abilities => Against::Abilities,
    );
    let proofs: Vec<Proof> = against
        .into_iter()
        .map(|(name, against)| {
            let cut = Effect::Reduce {
                share: 0.5,
                against,
            };
            mine(&name, &base, |f| f.effects.push(cut.clone()))
        })
        .collect();
    all_matter(&proofs);
}

#[test]
fn every_kind_of_control_matters() {
    // What each control stops: the foe casting, attacking, walking or dashing.
    let mut dashing: Case = kite();
    let mut leap = common::bolt(DamageType::Physical, 100.0, 3.0, 300.0);
    leap.dash = 600.0;
    dashing.1[0].abilities = vec![leap];
    let casting = duel();
    let cases = variants!(ControlKind:
        Stun => (ControlKind::Stun, casting.clone()),
        Airborne => (ControlKind::Airborne, casting.clone()),
        Root => (ControlKind::Root, kite()),
        Silence => (ControlKind::Silence, casting.clone()),
        Disarm => (ControlKind::Disarm, casting),
        Ground => (ControlKind::Ground, dashing),
        Sleep => (ControlKind::Sleep, duel()),
    );
    let proofs: Vec<Proof> = cases
        .into_iter()
        .map(|(name, (kind, base))| {
            let mut held = base.clone();
            held.0[0].abilities[0].range = 700.0;
            let mut with = held.clone();
            with.0[0].abilities[0].controls = vec![Control { kind, seconds: 1.5 }];
            (name, held, with)
        })
        .collect();
    all_matter(&proofs);
}

#[test]
fn a_cleanse_lifts_knock_ups_only_when_it_says_so() {
    let mut base = duel();
    base.1[0].abilities[0].controls[0].kind = ControlKind::Airborne;
    let lift = |airborne| {
        let effect = combat::PacketEffect::Cleanse { airborne };
        packet(effect, 0.0, combat::Aim::Caster)
    };
    let (_, _, not) = in_cast("airborne", &base, lift(false));
    let (_, _, yes) = in_cast("airborne", &base, lift(true));
    all_matter(&[("Cleanse.airborne".to_string(), not, yes)]);
}
