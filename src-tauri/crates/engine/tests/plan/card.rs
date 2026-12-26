//! What the "?" of an item or of a build opens.

use engine::plan::{card, whole_card, ItemQuestion, ItemSeat, SeenItem};
use engine::screens::{FactorKind, WhyCard, WhyRequest};

use crate::common::{id, missing_in_languages};
use crate::world::{db, effort, question};

const WORDS: [&str; 19] = [
    "lane", "encounter", "team", "tough", "toughTwo", "against", "againstTwo", "physical", "physicalTwo", "magic", "magicTwo",
    "hold", "holdTwo", "allies", "gold", "lead", "effect", "anEffect", "stats",
];
const PLACES: [&str; 4] = ["nearly", "close", "behind", "then"];

fn request(item: Option<&str>) -> WhyRequest {
    let order = ["Infinity Edge", "Warmog's Armor"].map(|name| id(db(), name)).to_vec();
    let mut asked = ItemQuestion { minute: 14.0, gold: Some(3000.0), ..question() };
    asked.me.items = Some(vec![SeenItem { id: id(db(), "Boots"), since: None }]);
    asked.enemies.iter_mut().for_each(|seat| *seat = ItemSeat { items: Some(Vec::new()), level: Some(9), ..seat.clone() });
    WhyRequest { question: asked, order, item: item.map(|name| id(db(), name)) }
}

fn whole(item: Option<&str>) -> WhyCard {
    whole_card(db(), db().book().unwrap(), &request(item), &effort()).unwrap()
}

fn weights(card: &WhyCard) -> Vec<f64> {
    let factors = card.factors.iter().map(|factor| (factor.weight, factor.fights));
    let ends = factors.chain(card.parts.iter().map(|part| (part.weight, part.fights)));
    ends.flat_map(|(weight, fights)| std::iter::once(weight).chain(fights)).chain(card.fights).collect()
}

#[test]
fn before_anything_is_known_everything_is_there_and_nothing_counts() {
    let asked = request(Some("Infinity Edge"));
    let empty = card(db(), db().book().unwrap(), &asked, &[]);
    assert!(!empty.known && empty.because.is_empty() && empty.second.is_none());
    assert!(weights(&empty).iter().all(|&weight| weight == 0.0));
    // Five enemies, my side, my gold and how far everyone is: the same as when it is known.
    assert_eq!(empty.factors.len(), 8);
    let known = whole(Some("Infinity Edge"));
    let who = |card: &WhyCard| card.factors.iter().map(|factor| (factor.kind, factor.champion.clone())).collect::<Vec<_>>();
    assert_eq!((who(&empty), empty.parts.len()), (who(&known), known.parts.len()));
}

#[test]
fn an_item_is_told_by_shares_of_what_it_gives() {
    let card = whole(Some("Infinity Edge"));
    assert!(card.known);
    assert!(weights(&card).iter().all(|weight| (0.0..=1.0).contains(weight)), "{card:?}");
    assert!((card.fights.iter().sum::<f64>() - 1.0).abs() < 0.05, "{:?}", card.fights);
    assert!((1..=2).contains(&card.because.len()), "{:?}", card.because);
    assert!(card.parts.iter().all(|part| part.item.is_none()));
    // The made-up item is its stats.
    assert!(card.parts[0].effect.is_none() && card.parts[0].weight > 0.9);
}

#[test]
fn what_joins_two_things_is_what_one_does_in_the_other() {
    // Early enough for the lane to count.
    let mut asked = request(Some("Infinity Edge"));
    asked.question.minute = 3.0;
    let card = whole_card(db(), db().book().unwrap(), &asked, &effort()).unwrap();
    let near = |one: f64, other: f64| assert!((one - other).abs() < 1e-6, "{one} and {other}: {card:?}");
    // The item is its stats alone, so they do in each fight all that it does.
    card.parts[0].fights.into_iter().zip(card.fights).for_each(|(stats, fight)| near(stats, fight));
    for factor in &card.factors {
        let enemy = factor.kind == FactorKind::Enemy;
        if enemy && factor.fights.iter().all(|&weight| weight > 0.0) {
            near(factor.fights.iter().sum(), factor.weight);
        }
        // Whoever I do not lane against has no part in the lane, however much both of them weigh.
        let seat = asked.question.enemies.iter().find(|seat| seat.champion == factor.champion);
        if enemy && seat.expect("one of the five").role != asked.question.me.role {
            assert_eq!(factor.fights[0], 0.0, "{factor:?}");
        }
    }
    assert!(card.fights[0] > 0.0 && card.factors.iter().any(|factor| factor.fights[0] > 0.0), "{card:?}");
}

#[test]
fn a_build_is_told_by_its_items() {
    let card = whole(None);
    for (scene, fight) in card.fights.into_iter().enumerate() {
        let items: f64 = card.parts.iter().map(|part| part.fights[scene]).sum();
        assert!((items - fight).abs() < 1e-6, "{card:?}");
    }
    let items: Vec<_> = card.parts.iter().map(|part| part.item).collect();
    assert_eq!(items, request(None).order.into_iter().map(Some).collect::<Vec<_>>());
    assert!((card.parts.iter().map(|part| part.weight).sum::<f64>() - 1.0).abs() < 1e-6);
    assert!(card.second.is_none(), "that is of one item");
}

#[test]
fn what_the_match_does_not_have_is_not_a_factor() {
    let mut asked = request(Some("Infinity Edge"));
    asked.question = ItemQuestion { me: asked.question.me, ..ItemQuestion::default() };
    let alone = whole_card(db(), db().book().unwrap(), &asked, &effort()).unwrap();
    assert!(alone.factors.is_empty() && alone.known, "{alone:?}");
    asked.question.gold = Some(500.0);
    let kinds: Vec<_> = card(db(), db().book().unwrap(), &asked, &[]).factors.into_iter().map(|factor| factor.kind).collect();
    assert_eq!(kinds, [FactorKind::Gold]);
}

#[test]
fn every_word_of_it_is_in_every_language() {
    let because = WORDS.map(|word| format!("why.because.{word}"));
    let keys: Vec<String> = because.into_iter().chain(PLACES.map(|place| format!("why.second.{place}"))).collect();
    assert_eq!(missing_in_languages(&keys), Vec::<String>::new());
}
