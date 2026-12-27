//! What the caller says is what counts, and what cannot be said is on the list.

mod common;

use combat::Effect;
use common::{at_11, close, each, fighter, item, person, sheets};
use fighters::{prepare, Person, Why};

#[test]
fn a_counter_the_caller_knows_wins_over_the_estimate() {
    let stacks = |counters: Vec<(String, f64)>| {
        let nasus = fighter(&Person { counters, ..at_11("Nasus") }, &[]);
        nasus.abilities[0].packets.iter().map(|packet| packet.amount.flat).sum::<f64>()
    };
    let known = |count| stacks(vec![("SiphoningStrikeStacks".to_string(), count)]);
    close(known(500.0) - known(100.0), 400.0);
    assert!(stacks(Vec::new()) > known(0.0) + 50.0, "without a figure one is estimated");
}

#[test]
fn stacks_grow_with_the_minutes() {
    let power = |minute| fighter(&Person { minute, ..person("Veigar", 16) }, &[]).stats.ability_power;
    assert!(power(30.0) > power(15.0) + 50.0, "{} then {}", power(15.0), power(30.0));
}

#[test]
fn without_ranks_the_points_are_spent_as_the_game_allows() {
    let champions: Vec<_> = sheets().champions().collect();
    each(&champions, |champion| {
        for level in 1..=18_u8 {
            let person = person(&champion.id, level);
            let [q, w, e, r] = prepare(sheets(), &person).expect("a sheet").ranks();
            let who = &champion.id;
            assert!(q.max(w).max(e) <= level.div_ceil(2), "{who} at {level}: {q} {w} {e}");
            assert!(q + w + e + r <= level + 1, "{who} at {level}: {q} {w} {e} {r}");
        }
    });
}

#[test]
fn a_unit_of_growth_and_a_transformation_are_read() {
    let ahri = prepare(sheets(), &person("Ahri", 16)).expect("a sheet");
    let (tear, _) = item("Archangel's Staff");
    let (whole, _) = item("Seraph's Embrace");
    let grown = ahri.with(&[(tear, 360.0)]);
    let turned = ahri.with(&[(whole, 0.0)]);
    close(grown.stats.mana, turned.stats.mana);
    assert!(grown.effects.iter().any(|effect| matches!(effect, Effect::Lifeline { .. })), "it became the other item");
}

#[test]
fn a_passive_two_items_share_works_once() {
    // Two items with Spellblade: one empowered attack, the stronger.
    let garen = fighter(&person("Garen", 11), &["Trinity Force", "Lich Bane"]);
    let empowered = garen.effects.iter().filter(|effect| matches!(effect, Effect::AfterCast { .. })).count();
    assert_eq!(empowered, 1);
}

#[test]
fn what_is_left_out_is_told() {
    let vayne = prepare(sheets(), &person("Vayne", 11)).expect("a sheet");
    let wall = vayne.left_out().iter().find(|left| left.from == "E" && left.why == Why::Guessed);
    assert!(wall.is_some_and(|left| left.size > 0.0), "the wall she may pin someone to: {:?}", vayne.left_out());
    let darius = prepare(sheets(), &person("Darius", 11)).expect("a sheet");
    let handle = darius.left_out().iter().find(|left| left.from == "Q" && left.why == Why::Conditional);
    assert!(handle.is_some_and(|left| left.size > 0.0), "the handle, for who stands too near: {:?}", darius.left_out());
    let (kraken, _) = item("Kraken Slayer");
    assert!(!vayne.item_left_out(kraken).is_empty());
    // Its healing starts eight seconds after the last blow.
    let (heart, _) = item("Warmog's Armor");
    assert!(vayne.item_left_out(heart).iter().any(|left| left.why == Why::OutsideFights));
}

#[test]
fn what_the_simulator_has_no_room_for_is_told() {
    // Every item with a passive that something sets off is more than it takes.
    let held: Vec<(u32, f64)> = sheets().items().map(|item| (item.id, 0.0)).collect();
    let (fighter, origins) = prepare(sheets(), &person("Garen", 11)).expect("a sheet").explained(&held);
    assert!(fighter.abilities.len() <= combat::MAX_CASTS);
    assert_eq!((fighter.abilities.len(), fighter.effects.len()), (origins.abilities.len(), origins.effects.len()));
    let set_off = fighter.effects.iter().filter(|effect| matches!(effect, Effect::Triggered { .. })).count();
    assert_eq!(set_off, combat::MAX_TRIGGERED);
    assert!(origins.dropped.iter().all(|left| left.why == Why::NoRoom) && !origins.dropped.is_empty());
}

#[test]
fn nobody_is_made_for_a_name_no_sheet_has() {
    assert!(prepare(sheets(), &person("Nobody", 5)).is_none());
}

/// Rules must come from the sheets: a name in the code is a rule for one champion or one item.
#[test]
fn only_the_counters_file_knows_names() {
    fn files(folder: &std::path::Path, out: &mut Vec<std::path::PathBuf>) {
        for entry in std::fs::read_dir(folder).expect("the source folder").flatten() {
            let path = entry.path();
            if path.is_dir() {
                files(&path, out);
            } else {
                out.push(path);
            }
        }
    }
    let mut found = Vec::new();
    files(std::path::Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/src")), &mut found);
    let champions = sheets().champions().map(|champion| champion.id.clone());
    let names: Vec<String> = champions.chain(sheets().items().map(|item| item.name.clone())).collect();
    for path in found {
        // The commands may name a champion to look at.
        if path.ends_with("counters.rs") || path.components().any(|part| part.as_os_str() == "cli") {
            continue;
        }
        let text = std::fs::read_to_string(&path).expect("a source file");
        let code = text.lines().filter(|line| !line.trim_start().starts_with("//"));
        for line in code {
            let named = names.iter().find(|name| line.contains(&format!("\"{name}\"")));
            assert!(named.is_none(), "{}: {line}", path.display());
        }
    }
}
