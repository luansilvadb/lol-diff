//! Enemy role inference. The client hides enemy positions in champion select, so each enemy
//! pick is assigned to the position that maximises the total fit over the whole team.

use gamedata::{Champion, ROLES};
use serde::{Deserialize, Serialize};

use crate::js::or_zero;
use crate::{Db, JsMap};

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub struct RolePick {
    #[cfg_attr(test, ts(type = "number"))]
    pub cell_id: i64,
    pub champion_id: Option<String>,
    // A role the client assigned (fixed), else null.
    #[cfg_attr(test, ts(type = "Role | null"))]
    pub role: Option<String>,
}

fn tag_role(tag: &str) -> Option<&'static str> {
    match tag {
        "Marksman" => Some("BOTTOM"),
        "Support" => Some("SUPPORT"),
        "Mage" | "Assassin" => Some("MIDDLE"),
        "Fighter" | "Tank" => Some("TOP"),
        _ => None,
    }
}

fn fit(champ: &Champion, role: &str) -> f64 {
    let plays = champ.positions.iter().any(|p| p == role);
    // Play rates: a role the champion is rarely played in (Teemo jungle) weighs little.
    if let Some(rates) = &champ.position_rates {
        let total = rates.values().fold(0.0, |a, &b| a + or_zero(b));
        if total > 0.0 {
            let rate = rates.get(role).copied().map_or(0.0, or_zero);
            return 2.0 * (rate / total) + if plays { 0.3 } else { 0.0 };
        }
    }
    let mut w = 0.0;
    if plays {
        w += 1.0 + 1.0 / champ.positions.len() as f64;
    }
    if champ.tags.first().and_then(|tag| tag_role(tag)) == Some(role) {
        w += 0.4;
    }
    w
}

// Every order of `roles`, the first ones keeping the earlier roles first.
fn permutations<'a>(roles: &[&'a str]) -> Vec<Vec<&'a str>> {
    if roles.len() <= 1 {
        return vec![roles.to_vec()];
    }
    let starting_with = |(at, &first): (usize, &&'a str)| {
        let mut rest = roles.to_vec();
        rest.remove(at);
        permutations(&rest).into_iter().map(move |order| [vec![first], order].concat())
    };
    roles.iter().enumerate().flat_map(starting_with).collect()
}

fn client_role(pick: &RolePick) -> Option<&str> {
    pick.role.as_deref().filter(|role| !role.is_empty())
}

/// cellId -> role for every pick with a role, fixed or inferred.
pub fn infer_roles(db: &Db, picks: &[RolePick]) -> JsMap<String> {
    let entry = |pick: &RolePick, role: &str| (pick.cell_id.to_string(), role.to_string());
    let fixed: JsMap<String> = picks.iter().filter_map(|p| Some(entry(p, client_role(p)?))).collect();
    let champion = |p: &RolePick| db.champion(p.champion_id.as_deref().filter(|id| !id.is_empty())?);
    let without_role = picks.iter().filter(|p| client_role(p).is_none());
    let free: Vec<(&RolePick, &Champion)> = without_role.filter_map(|p| Some((p, champion(p)?))).collect();
    let open: Vec<&str> = ROLES.iter().copied().filter(|r| !fixed.values().any(|taken| taken == r)).collect();
    let mut best: Vec<&str> = Vec::new();
    let mut best_score = -1.0;
    for order in permutations(&open) {
        let score = free.iter().zip(&order).fold(0.0, |s, ((_, champ), role)| s + fit(champ, role));
        if score > best_score {
            best_score = score;
            best = order;
        }
    }
    let assigned = free.iter().zip(&best).map(|((pick, _), role)| entry(pick, role));
    let taken = fixed.iter().map(|(cell, role)| (cell.to_string(), role.clone()));
    taken.chain(assigned).collect()
}
