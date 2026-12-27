//! Items the reading took without a word in 17.1 and had wrong, against the texts of the game.

mod common;

use common::{at, changed_item, close, piece};
use gamedata::gear::{Effect, On, Piece, Trigger};
use gamedata::kit::{ControlKind, Factor, Formula, HitKind, Stat};

const LEVELS: [u8; 3] = [11, 16, 18];

#[test]
fn dorans_shield_keeps_its_healing() {
    let heals = |patch: &str| {
        let regen = piece(&changed_item(patch, 1054).pieces, "Enduring Focus").clone();
        [false, true].map(|ranged| match &regen.for_owner(ranged).effects[0] {
            // All of it, for one who misses nearly everything.
            Effect::Hit(hit) => (hit.formula.value(1, 1, &|_| 1.0) * 10.0).round() / 10.0,
            other => panic!("{other:?}"),
        })
    };
    assert_eq!(heals("16.24"), [40.0, 30.0]);
    assert_eq!(heals("17.1"), [45.0, 27.0]);
}

// What an amount comes to with this share of health missing.
fn missing(formula: &Formula, level: u8, share: f64) -> f64 {
    formula.value(1, level, &|factor| match factor {
        Factor::Stat(of) if of.stat == Stat::MissingHealthFraction => share,
        _ => 0.0,
    })
}

#[test]
fn wits_end_goes_from_one_end_to_the_other_and_never_deals_both() {
    let pact: Vec<_> =
        changed_item("17.1", 3091).pieces.into_iter().filter(|piece| piece.name == "Pact of Mania").collect();
    let [strike, speed] = pact.as_slice() else { panic!("{pact:?}") };
    assert_eq!((strike.on, speed.on), (On::Target, On::Owner));
    let sum = |piece: &Piece, level: u8, share: f64| {
        let amounts = piece.effects.iter().map(|effect| match effect {
            Effect::Hit(hit) => missing(&hit.formula, level, share),
            Effect::Boost(boost) => missing(&boost.amount, level, share),
            other => panic!("{other:?}"),
        });
        amounts.sum::<f64>()
    };
    for (level, low) in LEVELS.into_iter().zip([32.647059, 41.470588, 45.0]) {
        // It starts below 80% of health and is all there at 30%.
        for (share, more) in [(0.0, 0.0), (0.2, 0.0), (0.45, 15.0), (0.7, 30.0), (0.9, 30.0)] {
            close(sum(strike, level, share), low + more);
        }
    }
    close(sum(speed, 18, 0.0), 0.07);
    close(sum(speed, 18, 1.0), 0.15);
}

#[test]
fn fatetaker_strikes_every_third_hit_and_heals_off_the_damage() {
    let severance = piece(&changed_item("17.1", 9503).pieces, "Spectral Severance").clone();
    assert_eq!(severance.trigger, Trigger::NthAttack { every: 3 });
    let [Effect::Hit(strike), Effect::Hit(heal), Effect::Control(slow)] = &severance.effects[..] else {
        panic!("{:?}", severance.effects)
    };
    assert_eq!((strike.kind, heal.kind, slow.kind), (HitKind::Magic, HitKind::Heal, ControlKind::Slow));
    let dealt = LEVELS.map(|level| at(&strike.formula, level));
    dealt.into_iter().zip([95.0, 170.0, 200.0]).for_each(|(found, value)| close(found, value));
    // A share of what was dealt, never a fifth of a point.
    let healed = |level: u8| {
        heal.formula.value(1, level, &|factor| match factor {
            Factor::Stat(of) if of.stat == Stat::DamageDealt => 100.0,
            _ => 0.0,
        })
    };
    LEVELS.into_iter().zip([30.71, 44.99, 44.99]).for_each(|(level, value)| close(healed(level), value));
    close(at(slow.strength.as_ref().expect("a strength"), 1), 0.3);
}
