//! Runes and spells, as items, are only those that real players have tried with the champion.

mod common;

use coach::tested::Tried;
use coach::{Lane, Page};
use common::tries::{all, brings, but, drawn, often, played};
use common::world;

#[test]
fn runes_and_spells_never_tried_are_not_recommended() {
    let Some(world) = world() else { return };
    for (seed, lane) in [(8, 0), (9, 4)] {
        let (who, known) = drawn(world, seed, lane);
        let Page { runes, spells, .. } = brings(world, &world.typical, &known).page;
        // The keystone, a rune of its tree, one of the other tree and the spell beside Flash.
        let never = [runes[0], runes[1], runes[4], spells[1]];
        let everything = all(world);
        let tried = Tried {
            runes: but(&everything.runes, &never),
            spells: but(&everything.spells, &never),
            ..everything
        };
        let advice = brings(world, &played(world, &who, &tried, &[], &often), &known);
        let second = advice.second.map(|(page, _)| page);
        for page in [Some(advice.page), second].into_iter().flatten() {
            assert_eq!((page.runes.len(), page.spells.len()), (6, 2), "{who}");
            assert!(
                page.runes.iter().all(|id| tried.runes.contains(id)),
                "{who}: {page:?}"
            );
            assert!(
                page.spells.iter().all(|id| tried.spells.contains(id)),
                "{who}: {page:?}"
            );
        }
    }
}

/// Flash is taken for granted, but not with a champion nobody plays with it.
#[test]
fn whoever_is_never_played_with_flash_gets_two_other_spells() {
    let Some(world) = world() else { return };
    let (flash, smite, ghost, ignite) = (4, 11, 6, 14);
    for (lane, right) in [(1, [ghost, smite]), (4, [ghost, ignite])] {
        let (who, known) = drawn(world, 10, lane);
        let tried = Tried {
            spells: [&right[..], &[smite]].concat(),
            ..all(world)
        };
        let table = played(world, &who, &tried, &[], &often);
        let spells = brings(world, &table, &known).page.spells;
        assert!(!spells.contains(&flash) && right.iter().all(|id| spells.contains(id)));
    }
}

#[test]
fn a_table_with_no_whole_page_says_nothing_of_runes() {
    let Some(world) = world() else { return };
    let (who, known) = drawn(world, 11, Lane::Top as usize);
    let everything = all(world);
    let tried = Tried {
        runes: everything.runes[..1].to_vec(),
        ..everything
    };
    let page = brings(world, &played(world, &who, &tried, &[], &often), &known).page;
    assert_eq!(page, brings(world, &world.typical, &known).page, "{who}");
}
