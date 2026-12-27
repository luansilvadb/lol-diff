//! The health a cast costs, which only the text of its cost tells.

use gamedata::kit::{HealthCost, HitKind};
use lazy_regex::regex;

use crate::formula::{self, Context};
use crate::text::{amount, Amount};

pub fn health_cost(ctx: &Context, cost_text: &str) -> Option<HealthCost> {
    let plain = regex!(r"<[^>]*>").replace_all(cost_text, "");
    // Markers and the words after each: "", "HPCost*100", "% of current health (", ...
    let parts: Vec<&str> = plain.split('@').collect();
    let (shown, _) = parts.get(1..)?.as_chunks::<2>();
    shown.iter().find_map(|[marker, after]| {
        let after = after.to_lowercase();
        let of_health = regex!(r"^\s*(?:%\s*(?:of\s+)?(?:current|max)\s+)?health\b");
        let found = of_health.find(&after)?;
        let value = formula::shown(ctx, marker).ok()?;
        // As a heal, so that a share of health is one of the champion's own.
        let Amount::Of(amount) = amount(&value, &after, &after, HitKind::Heal) else { return None };
        let per_second = after[found.end()..].trim_start().starts_with("per second");
        Some(HealthCost { amount, per_second, spared: None })
    })
}

#[cfg(test)]
mod tests {
    use gamedata::kit::{Factor, Scope, Stat};
    use serde_json::json;

    use super::*;
    use crate::game::Records;

    /// What the text makes of two values, for someone with 1000 health left of 2000.
    fn read(text: &str) -> Option<(f64, bool)> {
        let values = json!([
            { "name": "Share", "values": [0.0, 0.05, 0.05] },
            { "name": "Flat", "values": [30.0, 40.0, 50.0] },
        ]);
        let file = json!({
            "Characters/X/CharacterRecords/Root": {},
            "X/Q": { "__type": "SpellObject", "mSpell": { "DataValues": values } },
        });
        let records = Records::read("x", &file).expect("a root");
        let family = [records.spell("X/Q").expect("a spell")];
        let found = health_cost(&Context { records, family: &family, ranks: 2 }, text)?;
        let own = |factor: &Factor| match factor {
            Factor::Stat(of) if of.target || of.scope != Scope::Total => 0.0,
            Factor::Stat(of) if of.stat == Stat::CurrentHealth => 1000.0,
            Factor::Stat(of) if of.stat == Stat::Health => 2000.0,
            _ => 0.0,
        };
        Some((found.amount.value(2, 1, &own), found.per_second))
    }

    #[test]
    fn the_text_of_the_cost_says_how_much_health_and_of_which() {
        let near = |found: Option<(f64, bool)>, wanted: f64, per_second: bool| {
            let (amount, each) = found.expect("it costs health");
            assert!((amount - wanted).abs() < 1.0e-6 && each == per_second, "{amount} {each}");
        };
        near(read("<font color='#CC3300'>@Flat@ Health</font>"), 50.0, false);
        near(read("Costs @Share*100@% of current Health (@Tooltip@)"), 50.0, false);
        near(read("@Share*100@% Max Health, @Cost@ Mana"), 100.0, false);
        near(read("@Cost@ Mana and <font>@Share*100@% Current Health</font> Per Second"), 50.0, true);
        assert_eq!(read("@Cost@ Mana"), None);
    }
}
