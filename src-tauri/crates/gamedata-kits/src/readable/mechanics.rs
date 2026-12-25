//! One headline per mechanic, then what it deals, holds and gives.

use gamedata::kit::{Boost, Control, Hit, Mechanic};

use super::parts;

#[derive(Default)]
struct Held<'a> {
    hits: Vec<(&'static str, &'a [Hit])>,
    controls: &'a [Control],
    boosts: &'a [Boost],
}

fn held(of: &Mechanic) -> Held<'_> {
    use Mechanic as M;
    let mut held = Held::default();
    match of {
        M::EveryNth { hits, per_stack, controls, .. } => {
            (held.hits, held.controls) = (vec![("", hits.as_slice()), ("per stack ", per_stack.as_slice())], controls);
        }
        M::Stored { while_held, first, each, at_max, .. } => {
            held.hits = vec![("while held ", while_held), ("first ", first), ("each ", each)];
            held.boosts = at_max;
        }
        M::AfterCast { hits, controls, .. } | M::Mark { hits, controls, .. } | M::OnCooldown { hits, controls, .. } => {
            (held.hits, held.controls) = (vec![("", hits.as_slice())], controls);
        }
        M::Recast { hits, .. } | M::Proxy { hits, .. } | M::Echo { hits, .. } => held.hits = vec![("", hits)],
        M::AttackIs { hits } | M::WhileReady { hits, .. } => held.hits = vec![("", hits)],
        M::Magazine { last, .. } => held.hits = vec![("last shot ", last)],
        M::Stacking { boosts, .. } | M::Counter { boosts, .. } | M::Transform { boosts, .. } => held.boosts = boosts,
        _ => {}
    }
    held
}

// The fields that are not lists of effects, as the type names them.
fn headline(of: &Mechanic) -> String {
    let written = serde_json::to_value(of).unwrap_or_default();
    let Some((name, fields)) = written.as_object().and_then(|o| o.iter().next()) else {
        return format!("{of:?}");
    };
    let effects = ["hits", "per_stack", "controls", "while_held", "first", "each", "at_max", "last", "boosts"];
    let fields: Vec<String> = fields
        .as_object()
        .into_iter()
        .flatten()
        .filter(|(key, _)| !effects.contains(&key.as_str()) && !matches!(key.as_str(), "cooldown" | "total"))
        .map(|(key, value)| format!("{key}={}", value.to_string().replace('"', "")))
        .collect();
    let mut text = format!("{name} {}", fields.join(" "));
    match of {
        Mechanic::OnCooldown { cooldown, .. } => text += &format!(" cooldown={}", parts::formula(cooldown)),
        Mechanic::RapidFire { total: Some(total), .. } => text += &format!(" total={}", parts::formula(total)),
        _ => {}
    }
    text
}

pub fn lines(of: &Mechanic) -> Vec<String> {
    let held = held(of);
    let mut lines = vec![format!("  {}", headline(of))];
    for (label, hits) in held.hits {
        lines.extend(hits.iter().map(|h| format!("    {label}{}", parts::hit(h))));
    }
    lines.extend(held.controls.iter().map(|c| format!("    {}", parts::control(c))));
    lines.extend(held.boosts.iter().map(|b| format!("    {}", parts::boost(b))));
    lines
}
