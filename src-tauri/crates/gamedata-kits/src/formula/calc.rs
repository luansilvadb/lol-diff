//! A whole formula of `mSpellCalculations`.

use gamedata::kit::{Formula, HitKind};
use serde_json::Value as Json;

use super::algebra;
use super::context::{Context, DEEPEST};
use super::part::{part, sum, text};
use crate::node::kind;

#[derive(Clone, Debug, Default)]
pub struct Calculated {
    pub formula: Formula,
    /// The tooltip shows it times 100 with a percent sign.
    pub percent: bool,
    /// The damage type the formula declares, when it does.
    pub damage: Option<HitKind>,
}

fn declared(node: &Json) -> Option<HitKind> {
    match node.get("DamageType")?.as_u64()? {
        0 => Some(HitKind::Physical),
        1 => Some(HitKind::Magic),
        2 => Some(HitKind::True),
        _ => None,
    }
}

fn multiplied(ctx: &Context, node: &Json, formula: Formula, depth: u8) -> Result<Formula, String> {
    Ok(match node.get("mMultiplier") {
        Some(by) => algebra::mul(formula, part(ctx, by, depth)?),
        None => formula,
    })
}

fn calculation(ctx: &Context, node: &Json, depth: u8) -> Result<Calculated, String> {
    let percent = node.get("mDisplayAsPercent").and_then(Json::as_bool).unwrap_or(false);
    let found = match kind(node) {
        "GameCalculation" | "{e9a3c91d}" => {
            let parts = node.get("mFormulaParts").ok_or("a formula without parts")?;
            let formula = multiplied(ctx, node, sum(ctx, parts, depth)?, depth)?;
            Calculated { formula, percent, damage: declared(node) }
        }
        "GameCalculationModified" => {
            let base = named(ctx, text(node, "mModifiedGameCalculation")?, depth)?;
            let formula = multiplied(ctx, node, base.formula, depth)?;
            Calculated { formula, percent: percent || base.percent, damage: declared(node).or(base.damage) }
        }
        // The plain case; the other one needs a buff the match holds.
        "GameCalculationConditional" => named(ctx, text(node, "mDefaultGameCalculation")?, depth)?,
        other => return Err(format!("unknown formula type {other}")),
    };
    Ok(found)
}

/// The formula `name` of the spell or of its ability's records.
pub fn find(ctx: &Context, name: &str, depth: u8) -> Option<Result<Calculated, String>> {
    let (index, node) = ctx.family.iter().enumerate().find_map(|(i, s)| Some((i, s.calculation(name)?)))?;
    if depth >= DEEPEST {
        return Some(Err(format!("{name} refers to itself")));
    }
    // A formula found in a sibling record reads that record's names first.
    let ordered: Vec<_> = ctx.family.iter().skip(index).chain(ctx.family.iter().take(index)).copied().collect();
    Some(calculation(&Context { family: &ordered, ..*ctx }, node, depth + 1))
}

pub fn named(ctx: &Context, name: &str, depth: u8) -> Result<Calculated, String> {
    find(ctx, name, depth).unwrap_or_else(|| Err(format!("no formula named {name}")))
}
