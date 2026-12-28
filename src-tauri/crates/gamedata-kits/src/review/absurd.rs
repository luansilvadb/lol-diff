//! Figures no ability has, whatever the champion: they say that the reading, or the record it came
//! from, is wrong.

use gamedata::kit::{Ability, Attack, LeapTo, Mechanic, Slot, Target};
use serde_json::Value as Json;

use crate::game::Records;
use crate::sheet::flies_straight;

/// Rell's 315 base movement speed is the lowest in the champion data.
const SLOWEST: f64 = 315.0;
/// A line more than a fifth shorter than the basic attack is a likely range-field mismatch.
const SHORT: f64 = 0.8;
/// What the records cast this far is cast anywhere on the map (Gangplank's and Shen's ultimates);
/// 25000 is what they write where a script decides.
const MAP_WIDE: f64 = 30_000.0;

fn missile(ability: &Ability) -> Option<String> {
    let speed = ability.missile_speed.filter(|speed| ability.aimed && *speed < SLOWEST)?;
    Some(format!("speed: {speed:.0} is slower than anyone walks"))
}

fn reach(records: &Records, ability: &Ability, attack: &Attack) -> Option<String> {
    let aimed = ability.aimed && ability.slot != Slot::P;
    match ability.range {
        // An ultimate without one is counted as reaching across a fight: only what flies there does.
        None if aimed && ability.slot == Slot::R => {
            let there = records.named(&ability.spell).is_some_and(|spell| {
                let far = spell.current("castRangeValues", "castRange").into_iter().any(|range| range >= MAP_WIDE);
                far || flies_straight(&records.family(spell))
            });
            (!there).then(|| "range: none, and nothing it throws flies there".to_string())
        }
        None if aimed => Some("range: none, so it reaches no farther than an attack".to_string()),
        Some(range) if aimed && attack.ranged && ability.target == Target::Line && range < SHORT * attack.range => {
            Some(format!("range: a line of {range:.0} from a champion that attacks from {:.0}", attack.range))
        }
        _ => None,
    }
}

fn movement(ability: &Ability) -> Option<String> {
    let leap = ability.dash.filter(|leap| leap.distance.is_none() && leap.to != LeapTo::Ally)?;
    let how = if leap.blink { "blink" } else { "dash" };
    Some(format!("{how}: the sheet does not say how far"))
}

/// The key of every hit that follows another's rank, where it lists more figures than that key has
/// ranks: two keys' ranks ended up in one figure.
fn two_ranks(value: &Json, ranks: &dyn Fn(&str) -> usize, found: &mut Vec<String>) {
    let of = value.get("ranks_of").and_then(Json::as_str);
    let terms = value.get("formula").and_then(|formula| formula.get("t")).and_then(Json::as_array);
    if let (Some(of), Some(terms)) = (of, terms) {
        let figures = |term: &Json| term.get("c").and_then(Json::as_array).map_or(0, Vec::len);
        if terms.iter().map(figures).max().unwrap_or(0) > ranks(of) {
            let name = value.get("source").and_then(Json::as_str).unwrap_or_default();
            found.push(format!("{of}: rank: {name} lists more figures than {of} has ranks"));
        }
    }
    let inner: Box<dyn Iterator<Item = &Json>> = match value {
        Json::Array(list) => Box::new(list.iter()),
        Json::Object(map) => Box::new(map.values()),
        _ => return,
    };
    inner.for_each(|value| two_ranks(value, ranks, found));
}

/// One line for each thing no ability could be.
pub fn of(records: &Records, abilities: &[Ability], mechanics: &[Mechanic], attack: &Attack) -> Vec<String> {
    let mut lines = Vec::new();
    for ability in abilities {
        let at = super::label(ability);
        let found = [missile(ability), reach(records, ability, attack), movement(ability)];
        lines.extend(found.into_iter().flatten().map(|why| format!("{at}: {why}")));
    }
    let ranks = |slot: &str| {
        let own = abilities.iter().filter(|ability| format!("{:?}", ability.slot) == slot);
        own.map(|ability| usize::from(ability.ranks)).max().unwrap_or(0)
    };
    // As written, every hit is seen wherever the sheet holds it.
    for written in [serde_json::to_value(abilities), serde_json::to_value(mechanics)].into_iter().flatten() {
        two_ranks(&written, &ranks, &mut lines);
    }
    lines
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    #[test]
    fn a_projectile_slower_than_walking_is_told() {
        let thrown = |speed: f64| -> Ability {
            let sheet = json!({
                "slot": "W", "spell": "X", "ranks": 5, "resource": "None", "cast_time": 0.0,
                "range": 925.0, "missile_speed": speed, "target": "Area", "aimed": true,
            });
            serde_json::from_value(sheet).unwrap()
        };
        assert!(missile(&thrown(100.0)).is_some());
        assert_eq!(missile(&thrown(1450.0)), None);
        assert_eq!(missile(&thrown(315.0)), None);
    }

    #[test]
    fn a_line_shorter_than_a_ranged_attack_is_told() {
        let root = json!({ "Characters/Test/CharacterRecords/Root": { "__type": "CharacterRecords" } });
        let records = Records::read("test", &root).expect("a root record");
        let ability: Ability = serde_json::from_value(json!({
            "slot": "W", "spell": "TestW", "ranks": 5, "resource": "None", "cast_time": 0.0,
            "range": 390.0, "target": "Line", "aimed": true,
        }))
        .expect("an ability");
        let attack = Attack {
            range: 500.0,
            ranged: true,
            windup: 0.0,
            base_attack_speed: 1.0,
            attack_speed_ratio: 1.0,
            attack_speed_per_level: 0.0,
            base_growth_per_level: None,
            missile_speed: None,
            ranged_from_level: None,
        };
        assert!(reach(&records, &ability, &attack).is_some());
        let mut close = ability;
        close.range = Some(490.0);
        assert_eq!(reach(&records, &close, &attack), None);
    }

    #[test]
    fn a_hit_read_at_one_key_s_rank_with_another_s_figures_is_told() {
        let hit = json!({ "source": "X", "ranks_of": "R", "formula": { "t": [{ "c": [1, 2, 3, 4, 5] }] } });
        let mut found = Vec::new();
        two_ranks(&json!([{ "During": { "hits": [hit] } }]), &|_| 3, &mut found);
        assert_eq!(found.len(), 1);
    }
}
