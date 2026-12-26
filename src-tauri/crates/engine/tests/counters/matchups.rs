//! The champion detail's matchups.

use engine::champion_matchups;

use super::world::ALIKE;
use crate::common::pairs::Hand;
use crate::common::{db, with_pairs};

fn hand() -> Hand {
    let all = ["Darius", "Garen", "Vayne", "Teemo"].iter().fold(Hand::new(), |hand, id| hand.with(id, "TOP", ALIKE));
    all.against("Darius", "Garen", [3.0, 0.0, 0.0]).against("Darius", "Vayne", [-3.0, 0.0, 0.0])
}

#[test]
fn matchups_list_who_it_beats_and_who_beats_it_the_clearest_first() {
    let found = champion_matchups(&with_pairs(&hand()), "Darius", Some("TOP"));
    assert_eq!((found.strong[0].as_str(), found.weak[0].as_str()), ("Garen", "Vayne"));
    assert!(found.strong.iter().chain(&found.weak).all(|id| id != "Darius" && !id.starts_with("TOP")));
}

#[test]
fn without_a_lane_it_is_the_one_the_champion_is_played_in() {
    let db = with_pairs(&hand());
    assert_eq!(champion_matchups(&db, "Darius", None).strong, champion_matchups(&db, "Darius", Some("TOP")).strong);
}

#[test]
fn nothing_is_listed_for_whom_the_table_does_not_have_nor_without_it() {
    let empty = |found: engine::counters::Matchups| found.strong.is_empty() && found.weak.is_empty();
    assert!(empty(champion_matchups(&with_pairs(&hand()), "Nobody", Some("TOP"))));
    assert!(empty(champion_matchups(&db(), "Darius", Some("TOP"))));
}
