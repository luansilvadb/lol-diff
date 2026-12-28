//! What the official words promise, read by general rules alone.

use gamedata_kits::{promises, Promise};

fn said(words: &str) -> Vec<Promise> {
    promises(words).into_iter().map(|(promise, _)| promise).collect()
}

#[test]
fn damage_control_and_healing_are_read_through_the_tags() {
    let words = "Deals <magicDamage>@Damage@ magic damage</magicDamage>, <status>Stunning</status> the \
                 target.<br>Heals for @Heal@.";
    assert_eq!(said(words), [Promise::Magic, Promise::Stun, Promise::Heal]);
}

#[test]
fn words_that_take_a_promise_back_are_not_one() {
    assert_eq!(said("Gains immunity to slows."), []);
    assert_eq!(said("Reduces the physical damage taken."), [Promise::Reduction]);
    assert_eq!(said("Inflicts 40% reduced healing."), []);
}

#[test]
fn the_names_of_the_games_numbers_promise_nothing() {
    assert_eq!(said("Gains @ExecuteHeal@ gold."), []);
}

#[test]
fn a_second_cast_counts_only_when_it_does_something() {
    assert_eq!(said("Recast to end the effect early."), []);
    assert_eq!(said("Recast to deal damage again."), [Promise::Recast]);
}

#[test]
fn a_promise_comes_with_the_sentence_that_first_makes_it() {
    let found = promises("Shields an ally. Also shields nearby enemies. Deals true damage.");
    let shield = found.iter().find(|(promise, _)| *promise == Promise::Shield).map(|(_, sentence)| sentence.as_str());
    assert_eq!(shield, Some("shields an ally."));
}

#[test]
fn the_damage_a_share_is_taken_of_is_not_damage_dealt() {
    assert_eq!(said("Heals for 25% of physical damage dealt."), [Promise::Heal]);
    assert_eq!(said("Deals physical damage."), [Promise::Physical]);
}

#[test]
fn what_is_summoned_going_untargetable_is_no_promise_of_the_champions() {
    assert_eq!(said("Packmates become Untargetable and dash alongside."), []);
    assert_eq!(said("For the next 5 seconds, Tentacles are untargetable."), []);
    assert_eq!(said("Elise and her Spiderlings become Untargetable."), [Promise::Untargetable]);
    assert_eq!(said("Spider Form: Elise and her Spiderlings leap, becoming Untargetable."), [Promise::Untargetable]);
    assert_eq!(said("Packmates become Untargetable, and Naafiri becomes Untargetable."), [Promise::Untargetable]);
}
