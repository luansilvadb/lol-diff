//! What a second owner of the same item adds, and what an attack carries along (patch 16.24).

mod common;

use common::{at, close, item, piece, spell};
use gamedata::gear::{Effect, On, Piece, Shared};

fn shared(piece: &Piece) -> Shared {
    piece.shared.unwrap_or_else(|| panic!("{} adds up", piece.name))
}

/// The pieces of that name, which must all say the same of a second owner.
fn of(id: u32, name: &str) -> Shared {
    let mut named = item(id).pieces.iter().filter(|piece| piece.name == name && piece.shared.is_some());
    let first = shared(named.next().unwrap_or_else(|| panic!("{name} adds up")));
    assert!(named.all(|piece| piece.shared == Some(first)));
    first
}

#[test]
fn the_part_left_and_the_part_lost_are_told_apart() {
    // Locket: "shield is 25% effective on targets recently shielded by another one", for 20 s.
    let devotion = of(3190, "Devotion");
    close(devotion.share, 0.25);
    assert_eq!(devotion.seconds, Some(20.0));
    // Redemption: "50% less", on heal and damage, for 8 s.
    assert_eq!(item(3107).pieces.iter().filter(|piece| piece.shared.is_some()).count(), 2);
    let intervention = of(3107, "Intervention");
    close(intervention.share, 0.5);
    assert_eq!(intervention.seconds, Some(8.0));
    assert!(item(3190).unresolved.is_empty() && item(3107).unresolved.is_empty());
}

#[test]
fn a_second_heal_spell_heals_half_but_speeds_up_in_full() {
    let heal = spell(7);
    let [amount, speed] = &heal.pieces[..] else { panic!("{:?}", heal.pieces) };
    close(shared(amount).share, 0.5);
    assert!(shared(amount).seconds.is_some_and(|seconds| seconds > 0.0));
    assert!(matches!(speed.effects[..], [Effect::Boost(_)]));
    assert_eq!(speed.shared, None);
}

#[test]
fn auras_and_marks_of_one_name_do_not_add_up() {
    let one = Shared { seconds: None, share: 0.0 };
    let names = [
        (3071, "Carve"),
        (8010, "Vile Decay"),
        (3110, "Winter's Caress"),
        (6695, "Shield Reaver"),
        (3118, "Hatefog"),
        (3504, "Sanctify"),
        (3877, "Spellblade"),
    ];
    for (id, name) in names {
        assert_eq!(of(id, name), one, "{name}");
    }
    // One ally is Worthy of one Vow, but every owner is healed by their own.
    let vow: Vec<_> = item(3109).pieces.iter().filter(|piece| piece.name == "Sacrifice").collect();
    assert!(vow.iter().all(|piece| piece.shared.is_some() == (piece.on == On::Ally)));
}

#[test]
fn what_no_rule_limits_adds_up() {
    assert!(item(3050).pieces.iter().all(|piece| piece.shared.is_none()));
    // Only the mark is shared: each owner's blow lands in full.
    let blow = item(3877).pieces.iter().find(|piece| matches!(piece.effects[..], [Effect::Hit(_)]));
    assert!(blow.is_some_and(|piece| piece.shared.is_none()));
}

#[test]
fn bolts_carry_on_hit_effects() {
    let bolts = piece(&item(3085).pieces, "Wind's Fury");
    assert!(bolts.effects.contains(&Effect::OnHitBeside { share: 1.0 }));
    close(at(bolts.targets.as_ref().expect("a count of bolts"), 1), 2.0);
}

#[test]
fn each_champion_burning_adds_as_much() {
    let burning = item(2503).pieces.iter().flat_map(|piece| &piece.effects).find_map(|effect| match effect {
        Effect::ForEachHit { seconds, effects } => Some((*seconds, effects)),
        _ => None,
    });
    let (seconds, effects) = burning.expect("a bonus for each champion");
    close(seconds, 3.0);
    assert!(matches!(&effects[..], [Effect::Multiply(more)] if (more.share - 0.04).abs() < 1e-9));
    assert!(item(2503).unresolved.is_empty());
}
