//! The mana or energy a second that only the text of a cost tells.

use gamedata::kit::Upkeep;
use lazy_regex::regex;

use crate::formula::{self, algebra, Context};

/// What is taken each second, and what is left of `cost` to take once: where all the text says is
/// a second's worth, the list of costs holds that and nothing is taken on its own.
pub fn upkeep(ctx: &Context, cost_text: &str, cost: Vec<f64>) -> (Vec<f64>, Option<Upkeep>) {
    let plain = regex!(r"<[^>]*>").replace_all(cost_text, "").replace("@AbilityResourceName@", "Mana");
    let parts: Vec<&str> = plain.split('@').collect();
    let (shown, _) = parts.get(1..).unwrap_or_default().as_chunks::<2>();
    let mut upkeep = Upkeep::default();
    let mut once = false;
    for [marker, after] in shown {
        let after = after.to_lowercase();
        let Some(found) = regex!(r"^\s*(%\s*max\s+)?(?:mana|energy)\s+per\s+second").captures(&after) else {
            once = true;
            continue;
        };
        let listed = marker.eq_ignore_ascii_case("cost");
        let values = if listed { Some(cost.clone()) } else { value(ctx, marker) };
        let Some(values) = values else { continue };
        if found.get(1).is_some() {
            upkeep.share_of_max = values.first().map_or(0.0, |percent| percent / 100.0);
        } else {
            upkeep.per_second = values;
        }
    }
    if upkeep == Upkeep::default() {
        return (cost, None);
    }
    (if once { cost } else { Vec::new() }, Some(upkeep))
}

fn value(ctx: &Context, marker: &str) -> Option<Vec<f64>> {
    algebra::by_rank(&formula::shown(ctx, marker).ok()?.formula)
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;
    use crate::game::Records;

    fn read(text: &str) -> (Vec<f64>, Option<Upkeep>) {
        let values = json!([
            { "name": "ManaCostPerSecond", "values": [0.0, 35.0, 45.0] },
            { "name": "Share", "values": [0.0, 0.06, 0.06] },
        ]);
        let file = json!({
            "Characters/X/CharacterRecords/Root": {},
            "X/Q": { "__type": "SpellObject", "mSpell": { "DataValues": values } },
        });
        let records = Records::read("x", &file).expect("a root");
        let family = [records.spell("X/Q").expect("a spell")];
        upkeep(&Context { records, family: &family, ranks: 2 }, text, vec![60.0])
    }

    fn kept(per_second: &[f64], share_of_max: f64) -> Option<Upkeep> {
        Some(Upkeep { per_second: per_second.to_vec(), share_of_max })
    }

    #[test]
    fn the_text_of_the_cost_says_what_is_paid_once_and_what_each_second() {
        let each = kept(&[35.0, 45.0], 0.0);
        assert_eq!(read("@Cost@ + @ManaCostPerSecond@ Mana per second"), (vec![60.0], each.clone()));
        assert_eq!(read("@ManaCostPerSecond@ Mana per second"), (Vec::new(), each));
        assert_eq!(read("@Cost@ Mana per Second"), (Vec::new(), kept(&[60.0], 0.0)));
        assert_eq!(read("@Cost@ @AbilityResourceName@ per Second"), (Vec::new(), kept(&[60.0], 0.0)));
        let both = "@Cost@ Mana (+@Share*100@% Max Mana per second)";
        assert_eq!(read(both), (vec![60.0], kept(&[], 0.06)));
        assert_eq!(read("@Cost@ Mana Per Rocket"), (vec![60.0], None));
        assert_eq!(read("@Cost@ Mana and @Share*100@% Current Health Per Second"), (vec![60.0], None));
    }
}
