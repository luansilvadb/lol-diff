//! What gear that also helps allies gives to one who fights alone, by the game's words for each piece.

mod common;

use std::sync::OnceLock;

use combat::{simulate, Condition, Outcome, Scene};
use common::{read_gear, read_kits, triggered};
use fighters::{prepare, Person, Sheets, Why};
use gamedata::gear::{On, Piece};

#[derive(Clone, Copy, Debug)]
enum Held {
    Rune(u32),
    Item(u32),
    Spell(u32),
}

use Held::{Item, Rune, Spell};

/// The sheets as they are, and with nothing in them that also helps allies.
fn both() -> &'static [Sheets; 2] {
    static BOTH: OnceLock<[Sheets; 2]> = OnceLock::new();
    BOTH.get_or_init(|| {
        let (champions, kits) = read_kits();
        let whole = read_gear();
        let mut without = whole.clone();
        let helps = |piece: &Piece| piece.with_ally || matches!(piece.on, On::Allies | On::OwnerAndAlly);
        let items = without.items.iter_mut().map(|sheet| &mut sheet.pieces);
        let runes = without.runes.iter_mut().map(|sheet| &mut sheet.pieces);
        let spells = without.spells.iter_mut().map(|sheet| &mut sheet.pieces);
        items.chain(runes).chain(spells).for_each(|pieces| pieces.retain(|piece| !helps(piece)));
        [whole, without].map(|gear| Sheets::new(&champions, kits.clone(), gear))
    })
}

fn person(champion: &str, alone: bool, held: Option<Held>) -> (Person, Vec<(u32, f64)>) {
    let who = Person { champion: champion.into(), level: 11, minute: 18.0, alone, ..Default::default() };
    match held {
        Some(Rune(id)) => (Person { runes: vec![id], ..who }, Vec::new()),
        Some(Spell(id)) => (Person { spells: vec![id], ..who }, Vec::new()),
        Some(Item(id)) => (who, vec![(id, 0.0)]),
        None => (who, Vec::new()),
    }
}

fn fight(sheets: &Sheets, champion: &str, held: Held, alone: bool) -> Outcome {
    let made = |champion: &str, held: Option<Held>| {
        let (who, items) = person(champion, alone, held);
        prepare(sheets, &who).expect("the champion has a sheet").with(&items)
    };
    let mine = [made(champion, Some(held)), made("Jinx", None)];
    let theirs = [made("Darius", None), made("Ashe", None)];
    let people = if alone { 1 } else { 2 };
    simulate(Scene::Lane, &mine[..people], &theirs[..people]).expect("both sides stand")
}

/// Whether what it says of allies changes the fight, one against one or two against two.
fn matters(champion: &str, held: Held, alone: bool) -> bool {
    let [whole, without] = both();
    fight(whole, champion, held, alone) != fight(without, champion, held, alone)
}

#[test]
fn what_takes_an_ally_is_nothing_to_one_who_has_none() {
    let rows = [
        // "Guard allies within 350 units of you": with nobody guarded there is no shield.
        ("Lux", Rune(8465)),
        // "Slowing or Immobilizing an enemy champion near allies".
        ("Leona", Item(3876)),
        // "You leave a path behind that boosts allied champions' Move Speed".
        ("Leona", Item(2138)),
        // "Healing or Shielding an ally enhances you both", and "grants you both".
        ("Lulu", Item(3504)),
        ("Lulu", Item(6616)),
    ];
    for (champion, held) in rows {
        assert!(!matters(champion, held, true), "{champion} alone with {held:?}");
        assert!(matters(champion, held, false), "{champion} beside an ally with {held:?}");
    }
}

#[test]
fn what_takes_an_ally_takes_one_near() {
    let near = |champion: &str, held: Held| {
        let (who, items) = person(champion, false, Some(held));
        let made = prepare(&both()[0], &who).expect("the champion has a sheet").with(&items);
        let when: Vec<Condition> = triggered(&made).flat_map(|(_, when, _)| when.clone()).collect();
        when.into_iter().filter(|when| matches!(when, Condition::AllyWithin(_))).collect::<Vec<_>>()
    };
    // "Guard allies within 350 units of you", for either of the blows that set it off.
    assert_eq!(near("Lux", Rune(8465)), [Condition::AllyWithin(350.0); 2]);
    // "Near allies" is within the 1500 its speed reaches.
    assert_eq!(near("Leona", Item(3876)), [Condition::AllyWithin(1500.0)]);
    // Font of Life asks for nobody, and Lux may shield whomever she reaches.
    assert_eq!(near("Leona", Rune(8463)), []);
}

#[test]
fn what_is_for_the_owner_too_is_there_alone() {
    let rows = [
        // "Restores Health to you and the lowest health nearby allied champion".
        ("Leona", Rune(8463)),
        // "Grants yourself and nearby allies Move Speed", which its short text cuts to "nearby allies".
        ("Lulu", Item(2065)),
        // "Nearby allies, including yourself".
        ("Leona", Item(2524)),
        // "Restore Health to allied units", "a nova spreads that heals" and "grant nearby allies a Shield".
        ("Lulu", Item(3107)),
        ("Ahri", Item(3137)),
        ("Leona", Item(3190)),
        // "To you and target allied champion".
        ("Jinx", Spell(7)),
    ];
    for (champion, held) in rows {
        assert!(matters(champion, held, true), "{champion} alone with {held:?}");
    }
}

#[test]
fn what_an_ally_would_take_is_told_to_one_alone() {
    let told = |alone: bool| {
        let (who, _) = person("Lux", alone, Some(Rune(8465)));
        let prepared = prepare(&both()[0], &who).expect("the champion has a sheet");
        prepared.left_out().iter().any(|left| left.why == Why::NoAlly && left.from.contains("Guardian"))
    };
    assert!(told(true) && !told(false));
}
