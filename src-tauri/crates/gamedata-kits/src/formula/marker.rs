//! What stands between the `@` of a tooltip: a value's name, maybe of another spell
//! ("spell.CaitlynW:Damage"), maybe with decimals (".1") and a factor ("*100").

use super::calc::{self, Calculated};
use super::context::Context;

/// The value as the tooltip shows it: percent formulas and factors applied.
pub fn shown(ctx: &Context, marker: &str) -> Result<Calculated, String> {
    let (name, factor) = match marker.split_once('*') {
        Some((name, factor)) => (name, factor.parse::<f64>().map_err(|_| format!("unreadable factor in {marker}"))?),
        None => (marker, 1.0),
    };
    // "Value.0" asks for that many decimals.
    let name = match name.rsplit_once('.') {
        Some((head, decimals)) if decimals.bytes().all(|b| b.is_ascii_digit()) => head,
        _ => name,
    };
    let mut found = value(ctx, name.trim())?;
    let percent = if found.percent { 100.0 } else { 1.0 };
    found.formula = super::algebra::scale(found.formula, factor * percent);
    Ok(found)
}

fn value(ctx: &Context, name: &str) -> Result<Calculated, String> {
    if let Some((spell, rest)) = name.split_once(':') {
        let spell = spell.strip_prefix("spell.").or_else(|| spell.strip_prefix("Spell.")).unwrap_or(spell);
        let found = ctx.records.named(spell).ok_or_else(|| format!("no spell {spell}"))?;
        let family = ctx.records.family(found);
        // Another key's figures are listed by that key's own ranks.
        let ranks = ctx.records.key_of(&found).map_or(ctx.ranks, |(slot, key)| key.ranks(slot));
        return value(&Context { family: &family, ranks, ..*ctx }, rest);
    }
    if let Some(found) = calc::find(ctx, name, 0) {
        return found;
    }
    if let Some(formula) = ctx.data(name) {
        return Ok(Calculated { formula, ..Default::default() });
    }
    let lower = name.to_ascii_lowercase();
    let numbered = lower.strip_prefix("effect").and_then(|n| n.strip_suffix("amount")?.parse().ok());
    if let Some(formula) = numbered.and_then(|n| ctx.effect(n)) {
        return Ok(Calculated { formula, ..Default::default() });
    }
    let digits = |rest: &str| !rest.is_empty() && rest.bytes().all(|b| b.is_ascii_digit());
    if lower.strip_prefix('f').is_some_and(digits) {
        return Err(format!("{name} is worked out by the game's script"));
    }
    Err(format!("no value named {name}"))
}
