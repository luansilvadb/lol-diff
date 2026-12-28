//! The two abilities finished first and the starting item, which have to be further ahead the rarer
//! they are.

use std::collections::BTreeMap;

use coach::tested::{Keys, Outset, Usage, ALL};
use coach::{try_advise_skills, Lane, Typical};

use crate::common::keys::finished;
use crate::common::tries::{all, buys, little};
use crate::common::world;
use crate::margin_choices::{alone, table, telling, usual, Told, USUAL};

#[test]
fn abilities_hardly_anybody_finishes_first_have_to_be_far_enough_ahead() {
    let Some(world) = world() else { return };
    let mut told = Told::default();
    let keys = Keys {
        pairs: vec![12, 13, 21, 23, 31, 32],
        starts: vec![123, 132, 213, 231, 312, 321],
    };
    let champions = [
        ("Cassiopeia", Lane::Middle),
        ("Jinx", Lane::Bottom),
        ("Kayle", Lane::Top),
    ];
    for (who, lane) in champions {
        let known = alone(who, lane);
        let mut table = table(world, who, &all(world));
        if let Some(tested) = &mut table.tested {
            let lanes = BTreeMap::from([(ALL.to_string(), keys.clone())]);
            tested.skills.insert(who.to_string(), lanes);
        }
        let order = |table: &Typical| {
            let told = try_advise_skills(&world.sheets, table, &known, &little());
            finished(&told.expect("a sheet").order)
        };
        let free = order(&table);
        // The abilities unknown and the starting item told: the discount has nothing to hold here.
        let usage = Usage {
            begins: usual(&[1054]),
            ..Usage::default()
        };
        let silent = order(&telling(&table, who, usage));
        assert_eq!(silent, free, "{who}: nothing is known of them");
        for &pair in keys.pairs.iter().filter(|&&pair| pair != free) {
            let usage = Usage {
                pairs: BTreeMap::from([(pair, USUAL)]),
                ..Usage::default()
            };
            told.check([free, pair, order(&telling(&table, who, usage))]);
        }
    }
    told.both();
}

#[test]
fn a_starting_item_hardly_anybody_buys_has_to_be_far_enough_ahead() {
    let Some(world) = world() else { return };
    let mut told = Told::default();
    let starters: Vec<u32> = vec![1054, 1055, 1056, 1083, 1086];
    for who in ["Jinx", "Tristana"] {
        let known = alone(who, Lane::Bottom);
        let among = |ids: &[u32]| {
            let mut table = table(world, who, &all(world));
            let outset = Outset {
                items: ids.to_vec(),
                shards: Vec::new(),
            };
            if let Some(tested) = &mut table.tested {
                let lanes = BTreeMap::from([(ALL.to_string(), outset)]);
                tested.outset.insert(who.to_string(), lanes);
            }
            table
        };
        let start = |table: &Typical| {
            let bought = buys(world, table, &known).buy_now.buy;
            *bought.first().expect("there is gold to begin with")
        };
        let best = start(&among(&starters));
        for &other in starters.iter().filter(|&&id| id != best) {
            let two = among(&[best, other]);
            let usage = Usage {
                begins: usual(&[other]),
                ..Usage::default()
            };
            told.check([best, other, start(&telling(&two, who, usage))]);
            // The starting items unknown and the abilities told.
            let usage = Usage {
                pairs: BTreeMap::from([(12, USUAL)]),
                ..Usage::default()
            };
            assert_eq!(start(&telling(&two, who, usage)), best, "{who}");
        }
    }
    told.both();
}
