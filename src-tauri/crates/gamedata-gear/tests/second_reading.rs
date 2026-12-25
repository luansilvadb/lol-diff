//! What the second, independent reading of the item sheets found wrong, one test each.

mod common;

use common::{close, item, piece};
use gamedata::gear::{Condition, Effect, GearStat, GrowthEvent, On, Piece, Trigger};
use gamedata::kit::Factor;

fn pieces(id: u32, name: &str) -> Vec<&'static Piece> {
    item(id).pieces.iter().filter(|p| p.name == name).collect()
}

fn on(id: u32, name: &str, on: On) -> &'static Piece {
    pieces(id, name).into_iter().find(|p| p.on == on).unwrap_or_else(|| panic!("{id}: no {name} on {on:?}"))
}

#[test]
fn a_bonus_for_the_next_attacks_ends_with_them() {
    for (id, name, attacks) in
        [(2512, "Opening Barrage", 3), (3094, "Sharpshooter", 1), (3742, "Shipwrecker", 1), (3100, "Spellblade", 1)]
    {
        let held = pieces(id, name)
            .iter()
            .flat_map(|p| &p.effects)
            .any(|e| matches!(e, Effect::ForAttacks { attacks: n, .. } if *n == attacks));
        assert!(held, "{id} {name}");
    }
}

#[test]
fn what_the_owner_gains_is_not_given_to_the_target() {
    for (id, name) in [(3094, "Sharpshooter"), (3100, "Spellblade"), (3508, "Spellblade")] {
        let gives = |e: &Effect| matches!(e, Effect::Boost(_) | Effect::Restore { .. } | Effect::ForAttacks { .. });
        assert!(!pieces(id, name).iter().filter(|p| p.on == On::Target).any(|p| p.effects.iter().any(gives)));
    }
}

#[test]
fn takedown_stacks_kept_for_the_match_are_a_growth() {
    for id in [3008, 3168] {
        assert!(pieces(id, "Slay").is_empty());
        let slay = &item(id).growth[0];
        assert_eq!((slay.max, slay.sources[0].event), (Some(10.0), GrowthEvent::Takedown));
    }
}

#[test]
fn a_takedown_buff_counts_the_champions_taken_down() {
    let buff = on(6697, "Eminence", On::Owner);
    let Effect::Grant(grant) = &buff.effects[0] else { panic!("{:?}", buff.effects) };
    let mut factors = grant.amount.terms.iter().flat_map(|t| &t.factors);
    assert!(factors.any(|f| matches!(f, Factor::Stacks(name) if name == "Eminence")));
    assert!(item(6697).growth[0].per_unit.is_empty());
}

#[test]
fn a_restriction_on_who_may_buy() {
    assert!(item(3085).ranged_only);
    assert!(!item(3094).ranged_only);
}

#[test]
fn triggers_that_were_too_wide() {
    assert_eq!(piece(&item(3153).pieces, "Clawing Shadows").trigger, Trigger::NthAttack { every: 3 });
    assert!(piece(&item(3156).pieces, "Lifeline").conditions.contains(&Condition::DamageIsMagic));
    assert!(piece(&item(2522).pieces, "Mana Made Real").conditions.contains(&Condition::UsesMana));
    assert_eq!(piece(&item(3109).pieces, "Sacrifice").trigger, Trigger::Always);
}

#[test]
fn actives_aimed_at_one_unit_have_their_range() {
    assert_eq!(piece(&item(3146).pieces, "Lightning Bolt").range, Some(700.0));
    assert_eq!(piece(&item(3222).pieces, "Purify").range, Some(650.0));
    let dash = on(3152, "Supersonic", On::Owner);
    assert!(matches!(&dash.effects[0], Effect::Dash(d) if d.distance == Some(275.0)));
    assert!(dash.effects.contains(&Effect::ResetAttack));
}

#[test]
fn one_count_serves_both_sides_of_terminus() {
    let turns = pieces(3302, "Juxtaposition");
    assert_eq!(turns.len(), 1);
    let Effect::Stacking(stacks) = &turns[0].effects[0] else { panic!("{:?}", turns[0].effects) };
    assert_eq!((stacks.max, stacks.per_stack.len()), (3, 4));
}

#[test]
fn what_is_counted_once() {
    assert_eq!(pieces(6695, "Shield Reaver").len(), 1);
    let helia = on(6620, "Soul Siphon", On::Ally);
    assert!(matches!(helia.effects.last(), Some(Effect::Empty { name }) if name == "SoulCharges"));
    assert!(pieces(3137, "Life from Death").iter().any(|p| p.on == On::Allies));
}

#[test]
fn limits_on_how_often() {
    assert_eq!(piece(&item(4401).pieces, "Steadfast").per_cast, Some(1.0));
    assert!(piece(&item(8010).pieces, "Vile Decay").per_target);
    let blessing = pieces(3869, "Blessing of the Mountain");
    assert!(blessing.iter().all(|p| p.restarts_on_damage));
    let waits = |p: &&Piece| matches!(p.effects[0], Effect::Delayed { seconds: 2.0, .. });
    assert!(blessing.iter().any(waits));
}

#[test]
fn what_was_missing_or_only_told_in_part() {
    let kraken = piece(&item(6672).pieces, "Bring It Down");
    assert!(kraken.effects.contains(&Effect::LifeStealApplies { share: 1.0 }));
    let sky = piece(&item(6610).pieces, "Lightshield Strike");
    assert!(sky.effects.contains(&Effect::ExcessHealth { seconds: 8.0 }));
    assert!(item(6610).unresolved.is_empty());
    let growth = &item(3084).growth[0];
    assert!(growth.sources.iter().all(|s| s.event == GrowthEvent::ChampionHit));
    let health = growth.per_unit.iter().find_map(|e| match e {
        Effect::Grant(g) if g.stat == GearStat::Health => Some(g),
        _ => None,
    });
    close(f64::from(health.is_some() as u8), 1.0);
}
