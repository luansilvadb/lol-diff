//! How far and how wide a key goes and whom it lands on, where the reading of the records alone had
//! it wrong: each line is a sheet compared with the text of the game and corrected.

mod common;

use common::key;
use gamedata::kit::Slot::{self, E, Q, R, W};
use gamedata::kit::Target;

/// Compares all before telling, so that one update of the game shows everything it moved.
fn same<T: PartialEq + std::fmt::Debug>(rows: &[(&str, Slot, T)], of: impl Fn(&str, Slot) -> T) {
    let wrong: Vec<String> = rows
        .iter()
        .filter(|(champion, slot, by_hand)| of(champion, *slot) != *by_hand)
        .map(|(champion, slot, by_hand)| format!("{champion} {slot:?}: {:?}, by hand {by_hand:?}", of(champion, *slot)))
        .collect();
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

#[test]
fn a_key_reaches_as_far_as_the_game_lets_it() {
    let rows = [
        // The record of the key says anywhere, and that of its missile how far.
        ("Bard", Q, 950.0),
        ("Jhin", R, 3500.0),
        ("Hecarim", R, 1000.0),
        ("MissFortune", R, 1450.0),
        ("Sion", Q, 720.0),
        // Around the champion: the radius.
        ("Darius", Q, 460.0),
        ("Gnar", R, 475.0),
        ("Rell", R, 425.0),
        ("Rammus", R, 800.0),
        // What the reading left with no reach at all, which let it hit from any distance.
        ("Aatrox", Q, 625.0),
        ("Briar", E, 600.0),
        ("Ornn", W, 500.0),
        ("Pantheon", E, 525.0),
        ("Seraphine", R, 1200.0),
        ("Sett", W, 790.0),
        ("TahmKench", R, 250.0),
        ("Viego", W, 700.0),
        ("Zaahen", E, 350.0),
        // As far as he runs in the time of the leap, not as the charge starts.
        ("Warwick", R, 850.0),
        ("Zac", E, 1200.0),
        ("Nunu", W, 1750.0),
        // The game shows no range or one of 1; the record under it has the true one.
        ("Janna", W, 550.0),
        ("Kassadin", E, 600.0),
    ];
    same(&rows, |champion, slot| key(champion, slot).range.unwrap_or(0.0));
}

#[test]
fn what_harms_from_nowhere_reaches_around_the_champion() {
    // No file says how far these go: 400, as any key in reach of an attack and a step.
    for (champion, slot) in [("Garen", R), ("Malphite", E), ("Nasus", R), ("Nilah", R), ("Poppy", W), ("Shen", Q)] {
        assert_eq!(key(champion, slot).range, Some(400.0), "{champion}");
    }
    // One that only helps its owner needs none.
    assert_eq!(key("Olaf", R).range, None);
}

#[test]
fn a_skillshot_is_as_wide_as_the_game_draws_it() {
    let rows = [
        ("Ambessa", Q, 400.0),
        ("Ambessa", R, 130.0),
        ("Belveth", Q, 200.0),
        ("Cassiopeia", Q, 200.0),
        ("Ezreal", W, 160.0),
        ("Heimerdinger", R, 80.0),
        ("Naafiri", Q, 150.0),
        ("Pyke", R, 125.0),
        ("Rammus", R, 400.0),
        ("Rell", Q, 150.0),
        ("Seraphine", R, 320.0),
        ("Sett", W, 300.0),
        ("Skarner", E, 320.0),
        ("Syndra", W, 195.0),
        ("Velkoz", R, 175.0),
        ("Viego", R, 300.0),
        ("Warwick", R, 205.0),
        ("Xerath", W, 275.0),
        ("Yorick", E, 225.0),
    ];
    same(&rows, |champion, slot| key(champion, slot).width.unwrap_or(0.0));
}

#[test]
fn a_key_lands_on_one_or_on_all_as_its_text_says() {
    use Target::{Area, Cone, Line, Single};
    let rows = [
        // It finds one enemy by itself, or stops at the first one it meets.
        ("Ahri", W, Single),
        ("Belveth", E, Single),
        ("Briar", R, Single),
        ("Fiora", Q, Single),
        ("Fiora", W, Single),
        ("Heimerdinger", W, Single),
        ("Illaoi", E, Single),
        ("Kled", R, Single),
        ("Nautilus", Q, Single),
        ("Smolder", E, Single),
        // On the one with the least health; the others beside take the blow without the rest.
        ("Viego", R, Single),
        ("Warwick", R, Single),
        // Whoever is around, or on the way.
        ("Ambessa", E, Area),
        ("Brand", E, Area),
        ("Gnar", R, Area),
        ("Jhin", Q, Area),
        // Twice as much when it hits only one.
        ("Karthus", Q, Area),
        ("Katarina", Q, Area),
        ("MonkeyKing", E, Area),
        ("Rammus", R, Area),
        ("Lucian", Q, Line),
        ("MissFortune", Q, Line),
        ("Seraphine", R, Line),
        ("Pantheon", E, Cone),
    ];
    same(&rows, |champion, slot| key(champion, slot).target);
}

#[test]
fn a_key_carries_the_champion_as_far_as_it_says() {
    let rows = [
        ("Leblanc", W, 600.0),
        ("Nautilus", Q, 575.0),
        ("Shyvana", R, 1050.0),
        ("Skarner", E, 1700.0),
        ("Sylas", W, 400.0),
        ("Warwick", R, 850.0),
        ("XinZhao", E, 650.0),
        ("Zac", E, 1200.0),
    ];
    same(&rows, |champion, slot| key(champion, slot).dash.as_ref().and_then(|dash| dash.distance).unwrap_or(0.0));
    // From anywhere on the map, on whoever it marked and on an ally.
    for (champion, slot) in [("Briar", R), ("Sion", R), ("Galio", R)] {
        assert!(key(champion, slot).dash.is_some(), "{champion}");
    }
}
