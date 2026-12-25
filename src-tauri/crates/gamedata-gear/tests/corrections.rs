//! What a review of the sheets found wrong, one test each.

mod common;

use common::{at, close, first_hit, gear, item, piece, rune};
use gamedata::gear::{Condition, Effect, GearStat, On, Piece, Trigger};
use gamedata::kit::{Factor, Formula, Scope, Stat, Timing, When};
use gamedata_gear::{read_gear, Sources};

fn converted(id: u32) -> (GearStat, Formula) {
    let awe = piece(&item(id).pieces, "Awe");
    let Effect::Convert(convert) = &awe.effects[0] else { panic!("{:?}", awe.effects) };
    (convert.to, convert.amount.clone())
}

fn delayed(piece: &Piece) -> f64 {
    let wait = piece.effects.iter().find_map(|effect| match effect {
        Effect::Delayed { seconds, .. } => Some(*seconds),
        _ => None,
    });
    wait.expect("a delayed piece")
}

/// Every formula's count is a stat of the owner or one the sheet fills.
#[test]
fn no_formula_counts_what_nothing_fills() {
    let unfed = |findings: &[gamedata_gear::Finding]| {
        findings.iter().filter(|f| f.what.contains("nothing fills")).cloned().collect::<Vec<_>>()
    };
    assert_eq!(unfed(&gear().1), Vec::new());
    // The recordings hold a part of the items: where a whole patch is at hand, all of it too.
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../target");
    if let Ok(sources) = Sources::load(&root.join("gear/raw"), &root.join("fonte/base-nova")) {
        assert_eq!(unfed(&read_gear(&sources, "16.24").1), Vec::new());
    }
}

#[test]
fn awe_turns_bonus_mana_into_ability_power() {
    for (id, share) in [(3003, 0.01), (3040, 0.02)] {
        let (to, amount) = converted(id);
        assert_eq!(to, GearStat::AbilityPower);
        let factors: Vec<_> = amount.terms.iter().flat_map(|term| &term.factors).collect();
        let bonus_mana = |f: &&Factor| matches!(f, Factor::Stat(s) if s.stat == Stat::Mana && s.scope == Scope::Bonus);
        assert!(factors.iter().any(bonus_mana), "{factors:?}");
        close(at(&amount, 1), 1000.0 * share);
    }
}

#[test]
fn a_fight_opens_with_full_momentum() {
    let plate = piece(&item(3742).pieces, "Shipwrecker");
    assert_eq!(plate.trigger, Trigger::OpeningAttack);
    let hit = first_hit(plate);
    assert_eq!(hit.when, When::Always);
    close(at(&hit.formula, 1), 140.0);
}

#[test]
fn revitalize_counts_each_bonus_once() {
    let low_owner = rune(8453).pieces.iter().find(|p| p.conditions.contains(&Condition::OwnerBelow(0.4)));
    let granted: Vec<_> = low_owner.expect("a piece while low").effects.iter().collect();
    assert!(matches!(&granted[..], [Effect::Grant(g)] if g.stat == GearStat::HealingReceived), "{granted:?}");
}

#[test]
fn hollow_radiance_burns_once_and_erupts_once_per_death() {
    let pieces = &item(6664).pieces;
    let aura: Vec<_> = pieces.iter().filter(|p| p.name == "Immolate").collect();
    assert_eq!(aura.len(), 1);
    assert_eq!(aura[0].trigger, Trigger::DamageDealtOrTaken);
    let eruptions: Vec<_> = pieces.iter().filter(|p| p.name == "Desolate").map(|p| p.trigger).collect();
    assert_eq!(eruptions, [Trigger::UnitKill, Trigger::Takedown]);
}

#[test]
fn a_cast_that_hits_many_times_is_held_back() {
    assert_eq!(piece(&item(3042).pieces, "Shock").per_cast, None);
    let shock = item(3042).pieces.iter().find(|p| p.trigger == Trigger::AbilityHit).expect("ability damage");
    assert_eq!(shock.per_cast, Some(6.5));
    assert_eq!(item(3004).growth[0].per_cast, Some(6.5));
}

#[test]
fn stormsurge_strikes_late_and_bursts_from_the_dead() {
    let pieces = &item(4646).pieces;
    close(delayed(&pieces[0]), 2.0);
    let burst = &pieces[1];
    assert_eq!((burst.on, burst.radius), (On::Splash, Some(600.0)));
    assert!(burst.conditions.contains(&Condition::TargetDiesWithin(2.0)));
}

#[test]
fn cosmic_drive_answers_to_magic_and_true_damage() {
    assert_eq!(piece(&item(4629).pieces, "Spelldance").trigger, Trigger::MagicDamage);
    assert!(item(4629).review.is_empty(), "{:?}", item(4629).review);
}

#[test]
fn redemption_lands_after_its_delay() {
    let both: Vec<_> = item(3107).pieces.iter().filter(|p| p.name == "Intervention").collect();
    assert_eq!(both.len(), 2);
    both.iter().for_each(|p| close(delayed(p), 2.5));
}

#[test]
fn critical_strikes_give_back_more_of_the_flurry() {
    let back = |trigger| {
        let flurry = item(3032).pieces.iter().filter(|p| p.name == "Flurry" && p.trigger == trigger);
        let mut refunds = flurry.flat_map(|p| &p.effects).filter_map(|effect| match effect {
            Effect::Refund(refund) => refund.seconds.as_ref(),
            _ => None,
        });
        at(refunds.next().expect("a refund"), 1)
    };
    close(back(Trigger::Attack), 1.0);
    close(back(Trigger::CriticalStrike), 1.0);
}

#[test]
fn life_steal_reaches_the_cleave_and_the_crescent() {
    let drains = |p: &Piece| p.effects.contains(&Effect::LifeStealApplies { share: 1.0 });
    assert!(drains(piece(&item(3074).pieces, "Cleave")));
    assert!(drains(piece(&item(3074).pieces, "Ravenous Crescent")));
}

#[test]
fn champions_without_mana_get_health_from_dorans_ring() {
    let manaless: Vec<_> = item(1056).pieces.iter().filter(|p| p.conditions.contains(&Condition::Manaless)).collect();
    let healed = |p: &Piece| matches!(&p.effects[..], [Effect::Grant(g)] if g.stat == GearStat::HealthPerSecond);
    assert_eq!(manaless.len(), 2);
    assert!(manaless.iter().all(|p| healed(p)), "{manaless:?}");
}

#[test]
fn conqueror_stacks_by_what_hit() {
    let pieces: Vec<_> = rune(8010).pieces.iter().filter(|p| p.name == "Conqueror").collect();
    let adds = |p: &Piece| match &p.effects[0] {
        Effect::Stacking(stacking) => stacking.per_trigger,
        other => panic!("{other:?}"),
    };
    assert_eq!(pieces.iter().map(|p| p.trigger).collect::<Vec<_>>(), [Trigger::Attack, Trigger::AbilityHit]);
    assert_eq!((adds(pieces[0]), adds(pieces[0].for_owner(true)), adds(pieces[1])), (2, 1, 2));
    assert_eq!(pieces[1].per_cast, Some(4.0));
}

#[test]
fn burns_tick_as_the_game_does() {
    let torment = first_hit(piece(&item(6653).pieces, "Torment"));
    let Timing::Every { interval, seconds } = &torment.timing else { panic!("{:?}", torment.timing) };
    close(*interval, 0.5);
    close(at(seconds.as_ref().expect("a length"), 1), 3.0);
}
