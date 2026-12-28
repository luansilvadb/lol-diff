//! Where the reach of a key grows with its rank, as the record it was read from has it.

use gamedata::kit::Ability;

use super::numbers::GLOBAL;
use crate::formula::algebra::round;
use crate::game::{Records, Spell};

/// What `list`, rank 0 first, holds from rank 1 to `ranks`.
fn learned(list: &[f64], ranks: u8) -> Vec<f64> {
    let held = (1..=usize::from(ranks)).filter_map(|rank| list.get(rank).or(list.last()));
    held.map(|far| round(*far)).collect()
}

/// It never falls back and stays on the map: what falls is the filler of the record.
fn grows(by_rank: &[f64]) -> bool {
    let rises = by_rank.windows(2).all(|pair| pair[0] <= pair[1]);
    rises && by_rank.first() < by_rank.last() && by_rank.last().is_some_and(|far| *far < GLOBAL)
}

/// The list that says `range` at rank 1: the reach shown, the cast's own, or else a data value
/// that names one and grows.
fn reach(spell: &Spell, range: f64, ranks: u8) -> Vec<f64> {
    let begins = |list: Vec<f64>| Some(learned(&list, ranks)).filter(|held| held.first() == Some(&range));
    let shown = [spell.list("castRangeDisplayOverride"), spell.current("castRangeValues", "castRange")];
    let named = spell.data_names().filter(|name| {
        let name = name.to_ascii_lowercase();
        name.ends_with("range") || name.ends_with("distance")
    });
    let mut data = named.filter_map(|name| begins(spell.data(name)?));
    let found = shown.into_iter().find_map(begins).or_else(|| data.find(|held| grows(held)));
    found.filter(|held| grows(held)).unwrap_or_default()
}

/// Once every reach is settled, those that grow say so.
pub fn count(records: &Records, abilities: &mut [Ability]) {
    for ability in abilities {
        let (Some(range), Some(spell)) = (ability.range, records.named(&ability.spell)) else {
            continue;
        };
        ability.range_by_rank = reach(&spell, range, ability.ranks);
    }
}

#[cfg(test)]
mod tests {
    use serde_json::{json, Value as Json};

    use super::*;

    fn of(spell: Json, range: f64) -> Vec<f64> {
        let record = json!({ "mSpell": spell });
        reach(&Spell::new("A/E", &record), range, 5)
    }

    #[test]
    fn a_reach_the_cast_range_raises_with_the_rank_is_told_rank_by_rank() {
        let grows = json!({ "castRange": [900.0, 1000.0, 1050.0, 1100.0, 1150.0, 1200.0, 1250.0] });
        assert_eq!(of(grows, 1000.0), [1000.0, 1050.0, 1100.0, 1150.0, 1200.0]);
    }

    #[test]
    fn a_reach_held_in_a_data_value_counts_where_the_cast_range_is_another() {
        let held = json!({ "castRange": [300.0, 300.0], "DataValues": [
            { "name": "MaxRange", "values": [1050.0, 1200.0, 1350.0, 1500.0, 1650.0, 1800.0] },
        ] });
        assert_eq!(of(held, 1200.0), [1200.0, 1350.0, 1500.0, 1650.0, 1800.0]);
    }

    #[test]
    fn neither_the_filler_of_a_record_nor_a_flat_reach_shown_grows() {
        let filler = json!({ "castRange": [3000.0, 3000.0, 4500.0, 6000.0, 3000.0, 3000.0] });
        assert_eq!(of(filler, 3000.0), [0.0; 0]);
        let shown = json!({
            "castRangeDisplayOverride": [350.0, 350.0], "castRange": [300.0, 350.0, 400.0, 450.0, 500.0, 550.0],
        });
        assert_eq!(of(shown, 350.0), [0.0; 0]);
    }
}
