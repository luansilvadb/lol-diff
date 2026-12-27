//! Which sheets look like they need a complement: what the automatic reading could not say.

mod absurd;
mod plausible;

pub use absurd::of as absurd;

use gamedata::kit::{Ability, Hit, HitKind, Mechanic, When};

fn label(ability: &Ability) -> String {
    match &ability.form {
        Some(form) => format!("{:?}/{form}", ability.slot),
        None => format!("{:?}", ability.slot),
    }
}

// Damage the sheet holds but a reader adding up `Always` would take for none.
fn silent(ability: &Ability, mechanics: &[Mechanic]) -> bool {
    // What comes a while after the key is damage of the key all the same.
    let later =
        |m: &Mechanic| matches!(m, Mechanic::Later { slot, hits, .. } if *slot == ability.slot && !hits.is_empty());
    let damage = |h: &&Hit| matches!(h.kind, HitKind::Physical | HitKind::Magic | HitKind::True);
    // Totals only restate what a mechanic now holds.
    !mechanics.iter().any(later)
        && ability.hits.iter().any(|h| damage(&h) && h.when != When::Total)
        && !ability.hits.iter().filter(damage).any(|h| h.when == When::Always)
}

/// One line for each thing that makes a sheet suspect.
pub fn of(abilities: &[Ability], mechanics: &[Mechanic]) -> Vec<String> {
    let mut lines = Vec::new();
    for ability in abilities {
        let at = label(ability);
        let telling =
            |what: &str| what.starts_with("damage") || what == "mechanic" || what == "tooltip" || what == "trigger";
        let said = ability.unresolved.iter().filter(|u| telling(&u.what));
        lines.extend(said.map(|u| format!("{at}: {}: {}", u.what, u.why)));
        lines.extend(plausible::check(ability, mechanics).map(|why| format!("{at}: {why}")));
        if silent(ability, mechanics) {
            lines.push(format!("{at}: damage: nothing counts in a plain fight"));
        }
    }
    lines
}
