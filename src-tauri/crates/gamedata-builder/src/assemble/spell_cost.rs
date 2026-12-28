//! What a spell spends, as the client's cost line tells it, with the figures the line names taken
//! from the game's records of the spell, rank by rank.

use crate::model::{ChampionRecord, ClientSpell, DataValue, GameItem, SpellNumbers, SpellRecord, StringTable};
use crate::text;

/// The strings that name what "@AbilityResourceName@" stands for, by the record's kind of resource.
const RESOURCES: [(u64, &str); 2] = [(0, "game_ability_resource_mp"), (1, "game_ability_resource_energy")];

struct Spell<'a> {
    record: &'a ChampionRecord,
    spell: &'a SpellRecord,
    client: &'a ClientSpell,
    strings: &'a StringTable,
    lang: &'a str,
}

// The client's figures start at the first rank, as those of the record do.
fn spent(spell: &SpellRecord, client: &ClientSpell, rank: usize) -> Option<f64> {
    let told = client.cost_coefficients.get(rank - 1).copied().filter(|&cost| cost != 0.0);
    told.or_else(|| spell.cost.get(rank - 1).copied())
}

// The numbers of one rank as an item record holds its own, so a marker reads the same in both.
fn at_rank(numbers: &SpellNumbers, spent: Option<f64>, rank: usize) -> GameItem {
    let value = |name: &str, found: Option<&f64>| DataValue { name: name.into(), value: found.copied().unwrap_or(0.0) };
    let own = numbers.values.iter().map(|number| value(&number.name, number.values.get(rank)));
    let cost = value("Cost", spent.as_ref());
    let data_values = own.chain([cost]).collect();
    GameItem { data_values, calculations: numbers.calculations.clone(), ..Default::default() }
}

// "28/46/64 (+ 20% of Attack Damage)": what every rank adds alike is said once.
fn by_ranks(mut ranks: Vec<String>) -> String {
    if ranks.windows(2).all(|pair| pair[0] == pair[1]) {
        ranks.truncate(1);
    }
    let added = ranks.first().and_then(|first| first.find(" (").map(|at| first[at..].to_string()));
    match added.filter(|added| ranks.iter().all(|rank| rank.ends_with(added.as_str()))) {
        Some(added) => {
            let own: Vec<&str> = ranks.iter().map(|rank| &rank[..rank.len() - added.len()]).collect();
            format!("{}{added}", own.join("/"))
        }
        None => ranks.join("/"),
    }
}

impl Spell<'_> {
    // "Name", "Name*100" or "Spell.Other:Name*100".
    fn value(&self, marker: &str) -> Option<String> {
        if marker == "AbilityResourceName" {
            let (_, key) = RESOURCES.iter().find(|(kind, _)| *kind == self.record.resource)?;
            return self.strings.get(key).map(String::from);
        }
        let other = marker.strip_prefix("Spell.").and_then(|named| named.split_once(':'));
        let (spell, marker) = other.unwrap_or((&self.spell.name, marker));
        let none = SpellNumbers::default();
        let numbers = self.record.numbers.get(&spell.to_lowercase()).unwrap_or(&none);
        let ranks = (1..=self.spell.max_rank as usize).map(|rank| {
            let spent = spent(self.spell, self.client, rank);
            text::figure(&at_rank(numbers, spent, rank), marker, self.lang)
        });
        ranks.collect::<Option<Vec<_>>>().map(by_ranks)
    }

    // Whether the figure is the one the database already holds as the spell's cost.
    fn held(&self, marker: &str) -> bool {
        let cost = text::by_rank(&self.client.cost_coefficients, self.spell.max_rank);
        cost != "0" && self.value(marker).is_none_or(|value| value == cost)
    }
}

/// The name of the cost of the spell in `slot`.
pub(super) fn told(
    record: &ChampionRecord,
    slot: usize,
    client: &ClientSpell,
    strings: &StringTable,
    lang: &str,
) -> String {
    let Some(spell) = record.spells.get(slot) else { return text::plain(&client.cost) };
    let spell = Spell { record, spell, client, strings, lang };
    text::cost_type(&client.cost, |marker| spell.held(marker), |marker| spell.value(marker))
}
