//! The runes 27.1 (17.1 in the game's files) remade or brought back, against its own texts.

mod common;

use common::{at, changed, close};
use gamedata::gear::{Condition, Effect, Gear, On, Piece, RuneSheet, Trigger, UtilityKind};
use gamedata::kit::{Factor, Formula, Stat, Timing};

fn rune(gear: &Gear, id: u32) -> RuneSheet {
    gear.runes.iter().find(|rune| rune.id == id).cloned().expect("rune recorded")
}

fn new(id: u32) -> RuneSheet {
    rune(&changed("17.1"), id)
}

#[test]
fn first_strike_pays_thirty_percent_in_gold_or_twenty_from_afar() {
    let gold = |patch: &str| {
        let sheet = rune(&changed(patch), 8369);
        let share = sheet.utility.iter().rfind(|line| line.kind == UtilityKind::Gold).cloned().expect("gold");
        [share.amount, share.ranged].map(|amount| at(&amount.expect("a share"), 1))
    };
    assert_eq!(gold("16.24"), [0.5, 0.35]);
    assert_eq!(gold("17.1"), [0.3, 0.2001]);
}

// The healing with 1000 of 2000 health missing.
fn half_dead(formula: &Formula) -> f64 {
    formula.value(1, 18, &|factor| match factor {
        Factor::Stat(of) if of.stat == Stat::MissingHealth => 1000.0,
        Factor::Stat(of) if of.stat == Stat::MissingHealthFraction => 0.5,
        _ => 0.0,
    })
}

#[test]
fn second_wind_reads_its_share_in_points() {
    let heals = |patch: &str, ranged: bool| {
        let wind = rune(&changed(patch), 8444);
        let Effect::Hit(heal) = &wind.pieces[0].for_owner(ranged).effects[0] else { panic!("{wind:?}") };
        let Timing::Over(seconds) = &heal.timing else { panic!("{heal:?}") };
        (half_dead(&heal.formula), at(seconds, 1))
    };
    // 4% of the health missing over 10 s, then: 2.5% of it and up to 15, or 10 from afar, over 8 s.
    assert_eq!(heals("16.24", false), (40.0, 10.0));
    let [(melee, seconds), (ranged, _)] = [false, true].map(|ranged| heals("17.1", ranged));
    assert_eq!(seconds, 8.0);
    close(melee, 7.5 + 25.0);
    close(ranged, 4.995 + 25.0);
}

#[test]
fn titanborn_hardens_in_combat_and_then_sends_out_shockwaves() {
    let titan = new(8466);
    let [harder, wave] = &titan.pieces[..] else { panic!("{:?}", titan.pieces) };
    let shares: Vec<f64> = harder
        .effects
        .iter()
        .map(|effect| match effect {
            Effect::Multiply(more) => more.share,
            other => panic!("{other:?}"),
        })
        .collect();
    shares.iter().for_each(|share| close(*share, 0.07));
    assert_eq!((shares.len(), &harder.conditions[..]), (2, &[Condition::InCombat(3.5)][..]));
    // Over a fight of 20 s, a step a second and all of them from halfway come to the same.
    let steps: f64 = (0..20).map(|second| 0.01 * f64::from(second.min(7)) + 0.005 * f64::from(second < 7)).sum();
    close(steps, 0.07 * (20.0 - 3.5));

    assert_eq!((wave.trigger, wave.on, wave.radius), (Trigger::Attack, On::Area, Some(350.0)));
    assert_eq!(wave.conditions, [Condition::InCombat(7.0)]);
    close(at(wave.cooldown.as_ref().expect("a cooldown"), 1), 7.0);
    let shock = |piece: &Piece| match &piece.effects[..] {
        [Effect::Adaptive(hit), Effect::Control(slow)] => {
            (at(&hit.formula, 18), at(slow.strength.as_ref().expect("a strength"), 1), at(&slow.duration, 1))
        }
        other => panic!("{other:?}"),
    };
    // 4% of 2000 health up close and 1.5% from afar.
    let [melee, ranged] = [false, true].map(|ranged| shock(wave.for_owner(ranged)));
    close(melee.0, 80.0);
    close(ranged.0, 30.0);
    assert_eq!((melee.1, melee.2, ranged.1), (0.5, 0.75, 0.2));
}

#[test]
fn kleptomancy_counts_the_gold_it_always_finds() {
    let klepto = new(8359);
    let gold = klepto.utility.iter().find(|line| line.kind == UtilityKind::Gold).expect("gold");
    // Two attacks, five each when nothing better comes.
    close(at(gold.amount.as_ref().expect("an amount"), 1), 10.0);
    assert_eq!(klepto.unresolved.len(), 1, "{:?}", klepto.unresolved);
}
