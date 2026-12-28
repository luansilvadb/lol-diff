//! Items and boots have to be further ahead the rarer they are, which tells one from another and
//! never leaves a question without purchases. What answers the enemies has nothing to prove where
//! the team asks for it.

use coach::tested::{Tested, Usage};
use coach::{Lane, Match, Seat, Typical};
use gamedata::gear::{Effect, GearStat, ItemSheet};

use crate::common::tries::{all, buys, drawn};
use crate::common::{shipped, world, World, LANES};
use crate::margin_choices::{table, telling, RARE, USUAL};

/// Every item and pair of boots made by nearly everybody, but those `rare` picks.
fn seen(world: &World, table: &Typical, who: &str, rare: &dyn Fn(u32) -> bool) -> Typical {
    let tested = table.tested.as_ref().expect("a table");
    let tried = tested.champions[who].values().next().expect("played");
    let share = |id| if rare(id) { RARE } else { USUAL };
    let shares = |ids: &[u32]| ids.iter().map(|&id| share(id)).collect::<Vec<u32>>();
    let boots = world.gear.items.iter();
    let usage = Usage {
        items: shares(&tried.items),
        first: shares(&tried.first),
        second: shares(&tried.second),
        boots: boots.map(|item| (item.id, share(item.id))).collect(),
        ..Usage::default()
    };
    telling(table, who, usage)
}

/// The first finished item of an order.
fn first(world: &World, order: &[u32]) -> Option<u32> {
    let boots = |id: &u32| {
        let sheet = world.gear.items.iter().find(|sheet| sheet.id == *id);
        sheet.is_some_and(|sheet| sheet.stats.contains_key(&GearStat::MoveSpeed))
    };
    order.iter().copied().find(|id| !boots(id))
}

#[test]
fn a_first_item_hardly_anybody_makes_has_to_be_far_enough_ahead() {
    let Some(world) = world() else { return };
    let (mut kept, mut given_way) = (0, 0);
    for (seed, lane) in (1..=10).map(|seed| (seed, seed as usize % 5)) {
        let (who, known) = drawn(world, seed, lane);
        let table = table(world, &who, &all(world));
        let free = buys(world, &table, &known).order;
        let mine = first(world, &free);
        let rare = |id| Some(id) == mine;
        let held = buys(world, &seen(world, &table, &who, &rare), &known).order;
        assert!(held.len() >= 4, "{who}: {held:?}");
        match first(world, &held) == mine {
            true => kept += 1,
            false => given_way += 1,
        }
    }
    assert!(given_way > 0, "no near tie went to a common one");
    assert!(kept > 0, "no clear lead beat the common ones");
}

#[test]
fn what_answers_the_enemies_is_not_held_to_how_often_it_is_made() {
    let Some(world) = world() else { return };
    let cuts = |sheet: &ItemSheet| {
        let mut effects = sheet.pieces.iter().flat_map(|piece| &piece.effects);
        effects.any(|effect| matches!(effect, Effect::Grievous { .. }))
    };
    let magic = |sheet: &ItemSheet| sheet.stats.contains_key(&GearStat::MagicResist);
    let armor = |sheet: &ItemSheet| sheet.stats.contains_key(&GearStat::Armor);
    let through = |sheet: &ItemSheet| {
        let mut effects = sheet.pieces.iter().flat_map(|piece| &piece.effects);
        sheet.stats.contains_key(&GearStat::ArmorPenPercent)
            || sheet.stats.contains_key(&GearStat::MagicPenPercent)
            || effects.any(|effect| matches!(effect, Effect::Shred(_)))
    };
    type Answers<'a> = &'a dyn Fn(&ItemSheet) -> bool;
    type Mine = [(&'static str, Lane); 3];
    let usual: Mine = [
        ("Jax", Lane::Top),
        ("Jinx", Lane::Bottom),
        ("Leona", Lane::Support),
    ];
    // Penetration is for whoever deals the damage.
    let dealers: Mine = [
        ("Jinx", Lane::Bottom),
        ("Caitlyn", Lane::Bottom),
        ("Lux", Lane::Middle),
    ];
    let teams: [(Answers, Mine, [&str; 5]); 4] = [
        (
            &cuts,
            usual,
            ["Aatrox", "Warwick", "Vladimir", "Samira", "Soraka"],
        ),
        (
            &magic,
            usual,
            ["Rumble", "Lillia", "Syndra", "Ziggs", "Lux"],
        ),
        (&armor, usual, ["Darius", "LeeSin", "Zed", "Jinx", "Pyke"]),
        (
            &through,
            dealers,
            ["Ornn", "Rammus", "Galio", "Zed", "Nautilus"],
        ),
    ];
    // Where nobody asks for them they are held to it: it has to show somewhere.
    let mut held_alone = 0;
    for (answers, mine, team) in teams {
        let rare = |id| {
            let sheet = world.gear.items.iter().find(|sheet| sheet.id == id);
            sheet.is_some_and(answers)
        };
        let enemies = team.iter().zip(LANES);
        let enemies: Vec<Seat> = enemies
            .map(|(who, (lane, _))| Seat::at(who, lane))
            .collect();
        for (who, lane) in mine {
            let alone = Match {
                me: Seat::at(who, lane),
                ..Match::default()
            };
            let against = Match {
                enemies: enemies.clone(),
                ..alone.clone()
            };
            let table = table(world, who, &all(world));
            let seen = seen(world, &table, who, &rare);
            let order = |table: &Typical, known: &Match| buys(world, table, known).order;
            assert_eq!(
                order(&seen, &against),
                order(&table, &against),
                "{who} {team:?}"
            );
            held_alone += usize::from(order(&seen, &alone) != order(&table, &alone));
        }
    }
    assert!(held_alone > 0, "none of them was ever held to it");
}

/// With the discount on items added up over a whole path, Twisted Fate with Lethal Tempo was told
/// to buy nothing at all.
#[test]
fn every_question_comes_back_with_purchases() {
    let Some(world) = world() else { return };
    let tested: Tested = serde_json::from_str(coach::tested::KEPT).expect("the table reads");
    let mut table = shipped();
    table.tested = Some(tested.clone());
    let keystones: Vec<u32> = world
        .gear
        .runes
        .iter()
        .filter(|rune| rune.row == 0)
        .map(|rune| rune.id)
        .collect();
    let mut asked = vec![("TwistedFate".to_string(), Lane::Middle, 8008)];
    for (seed, lane) in [(1, 0), (2, 1), (3, 2), (4, 3), (5, 4)] {
        let (who, known) = drawn(world, seed, lane);
        let lane = known.me.lane.expect("drawn there");
        let runes = &tested.tried(&who, lane).expect("played").runes;
        let each = runes.iter().filter(|id| keystones.contains(id));
        asked.extend(each.map(|&id| (who.clone(), lane, id)));
    }
    for (who, lane, keystone) in asked {
        let mut known = Match {
            me: Seat::at(&who, lane),
            ..Match::default()
        };
        known.me.runes = Some(vec![keystone]);
        let order = buys(world, &table, &known).order;
        assert!(order.len() >= 4, "{who} with {keystone}: {order:?}");
    }
}
