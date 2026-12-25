//! An ability of which the tooltip only says the most it does (a full channel or charge) would
//! otherwise count as no damage at all.

use gamedata::kit::{Ability, HitKind, Slot, Unresolved, When};

pub fn count(abilities: &mut [Ability]) {
    for ability in abilities.iter_mut().filter(|a| a.slot != Slot::P) {
        let damage = |kind: HitKind| matches!(kind, HitKind::Physical | HitKind::Magic | HitKind::True);
        if ability.hits.iter().any(|h| damage(h.kind) && h.when == When::Always) {
            continue;
        }
        let Some(hit) = ability.hits.iter_mut().find(|h| damage(h.kind) && h.when == When::AtBest) else {
            continue;
        };
        hit.when = When::Always;
        let why = "only the most it can do is said; counted as that".to_string();
        ability.unresolved.push(Unresolved { what: "ceiling".to_string(), why });
    }
}
