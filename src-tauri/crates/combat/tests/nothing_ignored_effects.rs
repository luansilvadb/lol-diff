//! Every lasting effect does something.

mod common;

use combat::{
    Against, Bonus, Condition, Counted, Crowd, DamageType, Effect, Event, Filter, Formula,
    NthBeside, Rule, SecondAttack, Stacks, Strike,
};
use common::coverage::{all_matter, attacks_and_casts, duel, kite, mine, pairs, Proof};
use common::dummy::{flat, instant_bolt};

fn catalogue() -> Vec<(String, Effect)> {
    let every = attacks_and_casts();
    variants!(Effect:
        OnHit => Effect::OnHit(Strike::new(DamageType::True, Formula::flat(40.0))),
        AfterCast => Effect::AfterCast { hits: flat(200.0), cooldown: 2.0, crowd: Crowd::default() },
        OnCooldown => Effect::OnCooldown { counted: every, cooldown: 3.0, hits: flat(200.0) },
        EveryNth => Effect::EveryNth {
            counted: every, every: 3, per_target: true, hits: flat(100.0), per_stack: flat(10.0),
            crowd: Crowd::default(),
        },
        Stored => Effect::Stored {
            counted: every, max: 4, release: None, while_held: flat(10.0), first: Vec::new(),
            each: Vec::new(), at_max: Bonus::default(),
        },
        Mark => Effect::Mark {
            applied: Counted::ability(0), spent: Counted::ATTACKS, seconds: 4.0,
            hits: flat(150.0), crowd: Crowd::default(),
        },
        Burn => Effect::Burn { applied: every, seconds: 3.0, hits: flat(30.0) },
        Stacking => Effect::Stacking {
            per_attack: 1.0, per_cast: 0.0, per_second: 0.0, max: 5.0,
            each: Bonus { attack_damage: 10.0, ..Bonus::default() },
        },
        Stacks => Effect::Stacks(Stacks {
            per_attack: 1.0, max: 5.0, each: Bonus { attack_damage: 10.0, ..Bonus::default() },
            ..Stacks::default()
        }),
        WhileReady => Effect::WhileReady { ability: 0, hits: flat(80.0) },
        Reset => Effect::Reset { by: 1, reset: 0 },
        Magazine => Effect::Magazine { shots: 4, reload_seconds: 2.0, last: flat(50.0) },
        AttackIs => Effect::AttackIs { hits: flat(40.0) },
        SecondAttack => Effect::SecondAttack(SecondAttack {
            hits: flat(300.0), beside: 1.0, right: 0.8, ..SecondAttack::default()
        }),
        Armed => Effect::Armed { ability: 0, held: 2, flight_seconds: 2.0, hits: flat(80.0) },
        Proxy => Effect::Proxy {
            ability: None, max: 2, seconds: 5.0, hits: flat(20.0), replaces_attacks: false, interval: 0.0, on_hit: 0.0,
        },
        Echo => Effect::Echo {
            ability: 0, copied: Counted::ability(0).abilities, seconds: 6.0, hits: flat(100.0),
        },
        Amplify => Effect::Amplify { share: 0.2, when: Condition::Always },
        Execute => Effect::Execute { below: 0.15, ability: None },
        Shred => Effect::Shred { armor: 0.08, magic_resist: 0.08, max_stacks: 5.0, group: None },
        Reduce => Effect::Reduce { share: 0.2, against: Against::All },
        Lifeline => Effect::Lifeline {
            cooldown: 0.0,
            below: 0.4, shield: Formula::flat(400.0), heal: Formula::flat(100.0), seconds: 4.0,
            magic_only: false,
        },
        Barrier => Effect::Barrier { amount: Formula::flat(300.0), magic_only: false },
        SpellShield => Effect::SpellShield { cooldown: 0.0 },
        Stasis => Effect::Stasis { below: 0.4, seconds: 2.0, cooldown: 0.0 },
        Undying => Effect::Undying { seconds: 3.0, cooldown: 0.0 },
        AntiHeal => Effect::AntiHeal { seconds: 3.0 },
        SlowOnHit => Effect::SlowOnHit { share: 0.4, seconds: 1.5 },
        Speed => Effect::Speed { share: 0.4, seconds: 6.0 },
        Revive => Effect::Revive { health_share: 0.4, delay: 2.0, cooldown: 0.0 },
        Reflect => Effect::Reflect {
            kind: DamageType::Magic, damage: Formula::flat(30.0), anti_heal_seconds: 0.0,
        },
        Aura => Effect::Aura { each: Bonus { armor: 60.0, ..Bonus::default() }, radius: 0.0 },
        Triggered => Effect::Triggered {
            on: Event::Every, when: Vec::new(), does: Box::new(instant_bolt(150.0, 3.0)),
        },
        Rule => Effect::Rule(Rule::Empower { share: 0.2, of: Filter::Attacks }),
        NthBeside => Effect::NthBeside(NthBeside {
            counted: every, every: 3, targets: 1.0, hits: flat(200.0),
        }),
    )
}

/// A duel that goes to the death, so that what waits for low health happens.
fn deadly() -> common::coverage::Case {
    let mut case = duel();
    case.0[0].current_health = Some(900.0);
    case
}

/// A duel in which the first ability waits for mana, or it would be cast as soon as it is ready.
fn saving() -> common::coverage::Case {
    let mut case = duel();
    case.0[0].current_mana = Some(0.0);
    case
}

#[test]
fn every_effect_matters() {
    let proofs: Vec<Proof> = catalogue()
        .into_iter()
        .map(|(name, given)| {
            let low = ["Lifeline", "Stasis", "Undying", "Revive"];
            if low.iter().any(|l| name.ends_with(l)) {
                return mine(&name, &deadly(), |f| f.effects.push(given.clone()));
            }
            let base = match () {
                () if name.ends_with("Aura") || name.ends_with("NthBeside") => pairs(),
                () if name.ends_with("SlowOnHit") => kite(),
                () if name.ends_with("WhileReady") => saving(),
                () => duel(),
            };
            mine(&name, &base, |f| f.effects.push(given.clone()))
        })
        .collect();
    all_matter(&proofs);
}
