//! The parts of a formula that grow with the champion's level, some with their numbers named in
//! the spell's data values (the game hashes those types' names).

use gamedata::kit::Formula;
use serde_json::Value as Json;

use super::context::Context;
use super::part::{data, text};
use super::{algebra, curve};
use crate::node::field;

/// The value of a data value that does not change with the rank.
fn flat(ctx: &Context, name: &str) -> Result<f64, String> {
    let values = algebra::by_rank(&data(ctx, name)?).unwrap_or_default();
    Ok(values.first().copied().unwrap_or(0.0))
}

fn named(ctx: &Context, node: &Json, key: &str) -> Result<f64, String> {
    node.get(key).and_then(Json::as_str).map_or(Ok(0.0), |name| flat(ctx, name))
}

// Breakpoints whose start, step and jumps are data values.
fn named_steps(ctx: &Context, node: &Json) -> Result<Vec<f64>, String> {
    let breaks = node.get("{9823b29a}").and_then(Json::as_array).map_or(&[][..], Vec::as_slice);
    let breaks = breaks
        .iter()
        .map(|b| {
            let level = b.get("level").and_then(Json::as_u64).unwrap_or(0);
            let step = b.get("{b0d8b2ac}").and_then(Json::as_str).map(|name| flat(ctx, name)).transpose()?;
            Ok((level, step, named(ctx, b, "{ae9b464d}")?))
        })
        .collect::<Result<Vec<_>, String>>()?;
    Ok(curve::steps(flat(ctx, text(node, "{91d404a5}")?)?, named(ctx, node, "{bbd778a2}")?, &breaks))
}

// A data value of another spell.
fn elsewhere(ctx: &Context, node: &Json) -> Result<Formula, String> {
    let path = text(node, "SourceObject")?;
    let spell = ctx.records.spell(path).ok_or_else(|| format!("no spell {path}"))?;
    let family = [spell];
    data(&Context { family: &family, ..*ctx }, text(node, "DataValue")?)
}

/// None when the type is not one of these.
pub fn by_level(ctx: &Context, kind: &str, node: &Json) -> Result<Option<Formula>, String> {
    let levels = match kind {
        "ByCharLevelBreakpointsCalculationPart" => curve::breakpoints(node),
        "ByCharLevelInterpolationCalculationPart" => curve::interpolation(node),
        "ByCharLevelFormulaCalculationPart" => {
            curve::listed(node).ok_or_else(|| format!("no {:?} per level", field(node, "values").ok()))?
        }
        "{ee18a47b}" => {
            let start = flat(ctx, text(node, "StartDataValue")?)?;
            curve::between(start, flat(ctx, text(node, "EndDataValue")?)?, false, true)
        }
        "{4ce08984}" => named_steps(ctx, node)?,
        "{b22609db}" => {
            let first = flat(ctx, text(node, "{91d404a5}")?)?;
            curve::steps(first, flat(ctx, text(node, "{b2cd0eb0}")?)?, &[])
        }
        "{9e9e2e5c}" => return elsewhere(ctx, node).map(Some),
        _ => return Ok(None),
    };
    Ok(Some(algebra::curve(levels)))
}
