//! The champion detail's matchups.

use coach::draft::Measured;
use coach::Lane;
use engine::champion_matchups;
use engine::counters::Matchups;

use crate::common::strengths::{proven, Hand};
use crate::common::{db, with_strength};

fn hand() -> Hand {
    let all = ["Darius", "Garen", "Vayne", "Teemo", "Jax"].iter();
    let hand = all.fold(Hand::new(), |hand, id| hand.with(id, Lane::Top, 0.0, 0.0));
    let unsure = Measured { worth: 90.0, margin: 100.0 };
    hand.against("Darius", "Garen", Lane::Top, proven(300.0))
        .against("Darius", "Jax", Lane::Top, proven(124.0))
        .against("Darius", "Vayne", Lane::Top, proven(-250.0))
        .against("Darius", "Teemo", Lane::Top, unsure)
}

fn told(all: &[engine::counters::Matchup]) -> Vec<(&str, f64)> {
    all.iter().map(|one| (one.id.as_str(), one.gold)).collect()
}

#[test]
fn only_what_is_proven_is_listed_with_its_gold_in_tens_the_clearest_first() {
    let found = champion_matchups(&with_strength(&hand()), "Darius", Some("TOP"));
    assert_eq!(told(&found.strong), [("Garen", 300.0), ("Jax", 120.0)]);
    assert_eq!(told(&found.weak), [("Vayne", -250.0)]);
    assert_eq!((found.weak[0].measured.matches, found.weak[0].measured.margin), (100, 50.0));
}

#[test]
fn without_a_lane_it_is_the_one_the_champion_is_met_in_most() {
    let db = with_strength(&hand());
    assert_eq!(champion_matchups(&db, "Darius", None), champion_matchups(&db, "Darius", Some("TOP")));
}

#[test]
fn nothing_is_listed_without_proof_of_it() {
    let db_with = with_strength(&hand());
    for (id, lane) in [("Nobody", Some("TOP")), ("Nobody", None), ("Teemo", Some("TOP")), ("Darius", Some("MIDDLE"))] {
        assert_eq!(champion_matchups(&db_with, id, lane), Matchups::default(), "{id} {lane:?}");
    }
    assert_eq!(champion_matchups(&db(), "Darius", Some("TOP")), Matchups::default(), "a database without the table");
}
