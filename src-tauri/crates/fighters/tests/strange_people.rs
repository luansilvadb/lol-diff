//! People no match has, with what no one could hold: the program is built to stop at the first
//! panic, so what comes out has to be a fighter that can be fought, whatever went in.

mod common;

use std::sync::atomic::{AtomicUsize, Ordering};

use combat::{simulate, Effect, Scene};
use common::{each, item, person, sheets};
use fighters::{prepare, Person};

/// Levels, minutes and units of growth from nowhere.
const LEVELS: [u8; 4] = [0, 1, 30, 255];
const NUMBERS: [f64; 6] = [f64::NAN, f64::INFINITY, f64::NEG_INFINITY, -5.0, 0.0, 1.0e12];

#[test]
fn everything_there_is_holds_on_anyone() {
    let gear: Vec<(u32, bool)> = sheets().items().map(|item| (item.id, true)).collect();
    let runes = sheets().runes().map(|rune| (rune.id, false));
    let gear: Vec<_> = gear.into_iter().chain(runes).enumerate().collect();
    let rival = prepare(sheets(), &person("Garen", 11)).expect("a sheet").with(&[]);
    each(&gear, |&(n, (id, item))| {
        for (k, champion) in ["Ezreal", "Kassadin", "Jhin"].into_iter().enumerate() {
            let odd = NUMBERS[(n + k) % NUMBERS.len()];
            let who = Person {
                minute: odd,
                level: LEVELS[(n / 2 + k) % LEVELS.len()],
                runes: if item { vec![] } else { vec![id; 3] },
                ranks: (n % 2 == 0).then_some([0, 255, 9, 0]),
                ..person(champion, 11)
            };
            // Six of the same, one of them grown past anything.
            let held =
                if item { vec![(id, odd), (id, 0.0), (id, 0.0), (id, 0.0), (id, 0.0), (id, 0.0)] } else { vec![] };
            let one = prepare(sheets(), &who).expect("a sheet").with(&held);
            for scene in [Scene::Lane, Scene::TeamFight] {
                let found = simulate(scene, std::slice::from_ref(&one), std::slice::from_ref(&rival));
                assert!(found.is_ok(), "{champion} with {id}, minute {odd}: {found:?}");
            }
        }
    });
}

/// Six items that set much off by themselves, with runes and spells, take a fighter past sixteen
/// casts, which is more than a mask of its abilities is wide.
#[test]
fn a_build_that_sets_much_off_is_fought_by_every_champion() {
    let held = [
        "Crimson Lucidity",
        "Voltaic Cyclosword",
        "Profane Hydra",
        "Jak'Sho, The Protean",
        "Hollow Radiance",
        "Rod of Ages",
    ]
    .map(item);
    let loaded = |champion: &str| {
        let who = Person { runes: vec![8437, 8446, 8473, 8451], spells: vec![4, 14], ..person(champion, 18) };
        prepare(sheets(), &who).expect("a sheet").with(&held)
    };
    let champions: Vec<_> = sheets().champions().collect();
    let rival = loaded("Garen");
    let most = AtomicUsize::new(0);
    each(&champions, |champion| {
        let one = loaded(&champion.id);
        let set_off = one.effects.iter().filter(|effect| matches!(effect, Effect::Triggered { .. })).count();
        most.fetch_max(one.abilities.len() + set_off, Ordering::Relaxed);
        let found = simulate(Scene::TeamFight, std::slice::from_ref(&one), std::slice::from_ref(&rival));
        assert!(found.is_ok(), "{}: {found:?}", champion.id);
    });
    assert!(most.into_inner() > 16, "the build no longer goes past the width of a mask");
}

#[test]
fn nobody_and_nothing_known_is_told_apart() {
    assert!(prepare(sheets(), &person("Nobody", 11)).is_none());
    let lost = Person { runes: vec![0, u32::MAX], shards: vec![7], spells: vec![u32::MAX], ..person("Lux", 11) };
    let bare = prepare(sheets(), &person("Lux", 11)).expect("a sheet").with(&[]);
    let found = prepare(sheets(), &lost).expect("a sheet").with(&[(u32::MAX, f64::NAN)]);
    assert_eq!(found.stats.health, bare.stats.health);
}
