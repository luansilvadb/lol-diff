//! The positions a champion is played in, the most popular first.

use gamedata::{OrderedMap, Role};

use crate::js;
use crate::model::{DdChampion, MerakiChampion, Rate};

fn position_of_tag(tag: &str) -> Option<&'static str> {
    Some(match tag {
        "Marksman" => "BOTTOM",
        "Support" => "SUPPORT",
        "Mage" | "Assassin" => "MIDDLE",
        "Fighter" | "Tank" => "TOP",
        _ => return None,
    })
}

// Each once, at its first place.
fn unique(all: impl Iterator<Item = Role>) -> Vec<Role> {
    let mut out: Vec<Role> = Vec::new();
    for role in all {
        if !out.contains(&role) {
            out.push(role);
        }
    }
    out
}

/// Meraki's positions (else what the tags suggest), joined with the ones that have play rates.
pub(super) fn positions(
    en: &DdChampion,
    meraki: Option<&MerakiChampion>,
    rates: Option<&OrderedMap<Rate>>,
) -> (Vec<Role>, Option<OrderedMap<f64>>) {
    let base = match meraki {
        Some(meraki) if !meraki.positions.is_empty() => meraki.positions.clone(),
        _ => unique(en.tags.iter().filter_map(|tag| position_of_tag(tag)).map(String::from)),
    };
    let Some(rates) = rates else { return (base, None) };
    let mut shares = OrderedMap::new();
    for (position, rate) in rates {
        let position = if position == "UTILITY" { "SUPPORT" } else { position.as_str() };
        shares.insert(position.to_string(), js::round(rate.play_rate.unwrap_or(0.0) * 100.0) / 100.0);
    }
    let share = |role: &Role| shares.get(role).copied().unwrap_or(0.0);
    let rated = shares.keys().filter(|role| share(role) > 0.0).cloned();
    let mut positions = unique(rated.chain(base));
    positions.sort_by(|a, b| share(b).total_cmp(&share(a)));
    (positions, Some(shares))
}
