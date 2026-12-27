//! What takes an ally beside the owner, and what the owner gets alone too (patch 16.24).

mod common;

use common::{item, piece, rune, spell};
use gamedata::gear::{On, Piece, Trigger};

fn for_several(pieces: &'static [Piece]) -> Vec<&'static Piece> {
    pieces.iter().filter(|piece| matches!(piece.on, On::Allies | On::OwnerAndAlly)).collect()
}

#[test]
fn what_takes_an_ally_says_so() {
    // "Guard allies within 350 units of you", and only "while guarding" is there a shield.
    let guards = &rune(8465).pieces;
    assert_eq!(guards.len(), 2);
    assert!(guards.iter().all(|guard| guard.with_ally && guard.radius == Some(350.0)));
    // "Slowing or Immobilizing an enemy champion near allies": the owner has its part, but not alone.
    let sled = piece(&item(3876).pieces, "Going Sledding");
    assert_eq!((sled.on, sled.radius, sled.with_ally), (On::OwnerAndAlly, Some(1500.0), true));
}

#[test]
fn the_trail_of_an_elixir_is_for_those_behind() {
    // "Grants 300 Health, 25% Tenacity": the owner's. "A path behind that boosts allied champions": not.
    let [own, trail] = &item(2138).pieces[..] else { panic!("{:?}", item(2138).pieces) };
    assert_eq!((own.on, own.with_ally), (On::Owner, false));
    assert_eq!((trail.on, trail.with_ally), (On::Ally, true));
}

#[test]
fn what_is_for_the_owner_too_takes_nobody() {
    // "Restore Health to allied units", "a nova spreads that heals", "grant nearby allies a Shield" and
    // "to you and target allied champion": each one counts the owner in.
    for pieces in [&item(3107).pieces, &item(3137).pieces, &item(3190).pieces, &spell(7).pieces] {
        let both = for_several(pieces);
        assert!(!both.is_empty() && both.iter().all(|piece| !piece.with_ally), "{both:?}");
    }
    // Nobody heals or shields an ally alone: what that sets off needs no word of its own.
    let sanctify = piece(&item(3504).pieces, "Sanctify");
    assert_eq!((sanctify.trigger, sanctify.with_ally), (Trigger::Support, false));
}

#[test]
fn guardian_shields_its_owner_and_one_ally() {
    // "If you or the ally take more than a small amount of damage [...], both of you gain a shield":
    // everyone near is guarded, and the shield is for two.
    let guards = &rune(8465).pieces;
    assert!(!guards.is_empty() && guards.iter().all(|guard| guard.on == On::OwnerAndAlly), "{guards:?}");
}

#[test]
fn guardian_is_one_shield_whatever_sets_it_off() {
    let [last, hurt] = &rune(8465).pieces[..] else { panic!("{:?}", rune(8465).pieces) };
    assert_eq!((last.trigger, hurt.trigger), (Trigger::Lethal, Trigger::DamageTaken));
    // The same shield on the same wait: that is what tells one effect from two.
    assert!(last.cooldown.is_some());
    assert_eq!((&last.name, &last.effects, &last.cooldown), (&hurt.name, &hurt.effects, &hurt.cooldown));
}
