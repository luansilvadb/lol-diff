//! What the second, independent reading of the rune sheets found wrong, one test each.

mod common;

use common::{at, close, piece, rune};
use gamedata::gear::{Condition, Effect, On, Piece, RuneSheet, Trigger};

fn pieces(sheet: &'static RuneSheet) -> impl Iterator<Item = &'static Piece> {
    sheet.pieces.iter()
}

fn delay(piece: &Piece) -> f64 {
    let wait = piece.effects.iter().find_map(|effect| match effect {
        Effect::Delayed { seconds, .. } => Some(*seconds),
        _ => None,
    });
    wait.expect("a delayed piece")
}

fn says(sheet: &RuneSheet, words: &str) -> bool {
    sheet.unresolved.iter().any(|u| u.why.contains(words))
}

#[test]
fn what_lands_later() {
    close(delay(piece(&rune(8237).pieces, "Scorch")), 1.0);
    close(delay(piece(&rune(9111).pieces, "Triumph")), 1.0);
    let burst = pieces(rune(8439)).find(|p| p.on == On::Around).expect("the burst");
    close(delay(burst), 2.5);
}

#[test]
fn cooldowns_and_conditions_that_were_missing() {
    for p in pieces(rune(8214)) {
        close(at(p.cooldown.as_ref().expect("Aery is away a while"), 1), 3.0);
    }
    assert!(piece(&rune(8139).pieces, "Taste of Blood").conditions.contains(&Condition::OwnerBelow(1.0)));
}

#[test]
fn the_comet_hits_an_area_and_harder_from_afar() {
    let comets: Vec<_> = pieces(rune(8229)).collect();
    assert_eq!(comets.len(), 2);
    assert!(comets.iter().all(|p| p.on == On::Area && p.radius == Some(140.0) && p.range.is_none()));
    let dealt = |p: &Piece| match &p.effects[0] {
        Effect::Adaptive(hit) => at(&hit.formula, 1),
        other => panic!("{other:?}"),
    };
    close(dealt(comets[1]) / dealt(comets[0]), 1.75 / 1.25);
}

#[test]
fn a_bonus_for_three_attacks() {
    let hail = pieces(rune(9923)).find(|p| p.on == On::Owner).expect("the attack speed");
    assert!(matches!(&hail.effects[0], Effect::ForAttacks { attacks: 3, .. }));
    assert!(says(rune(9923), "cap"));
}

#[test]
fn what_holds_only_against_allies_or_on_a_low_target_is_not_granted() {
    let weakens = |p: &Piece| p.effects.iter().any(|e| matches!(e, Effect::Weaken { .. }));
    assert!(!pieces(rune(8351)).any(weakens));
    assert!(says(rune(8351), "allies"));
    assert!(pieces(rune(8453)).all(|p| p.trigger != Trigger::Support));
    assert!(says(rune(8453), "below 40%"));
}

#[test]
fn what_no_type_holds_is_declared() {
    assert!(says(rune(8465), "guarded ally"));
    assert!(pieces(rune(8465)).any(|p| p.trigger == Trigger::Lethal));
    assert!(says(rune(8313), "ability rank"), "{:?}", rune(8313).unresolved);
    assert!(says(rune(8316), "different stats"));
}
