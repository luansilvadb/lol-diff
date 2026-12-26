//! A record's calculations turned into formulas, for a melee or a ranged owner.

mod algebra;
mod level;
mod part;
mod stat;

pub use algebra::{add, clamp, constant, factor, mul, scale, stat as stat_formula};

use gamedata::kit::Formula;
use gamedata_kits::node::kind;
use serde_json::Value as Json;

use crate::record::Record;

/// A figure that goes from `start` at level 1 to `end` at level 18.
pub fn by_level(start: f64, end: f64) -> Formula {
    algebra::curve(level::between(start, end, false, true))
}

/// Calculations that name one another must not loop.
const DEEPEST: u8 = 8;

pub struct Calc<'a> {
    pub record: &'a Record,
    pub ranged: bool,
    /// Told the name of each data value read.
    pub read: &'a dyn Fn(&str),
}

impl Calc<'_> {
    pub fn value(&self, name: &str) -> Result<f64, String> {
        (self.read)(name);
        self.record.value(name).ok_or_else(|| format!("no data value {name}"))
    }

    pub fn named(&self, name: &str, depth: u8) -> Result<Formula, String> {
        if depth > DEEPEST {
            return Err(format!("calculations loop at {name}"));
        }
        let node = self.record.calc(name).ok_or_else(|| format!("no calculation {name}"))?;
        self.calculation(node, depth)
    }

    // The multiplier over the whole sum is itself a part.
    fn multiplied(&self, formula: Formula, node: &Json, key: &str, depth: u8) -> Result<Formula, String> {
        match node.get(key) {
            Some(by) => Ok(mul(formula, self.part(by, depth)?)),
            None => Ok(formula),
        }
    }

    fn conditional(&self, node: &Json, depth: u8) -> Result<Formula, String> {
        let requirement = node.pointer("/mConditionalCalculationRequirements/__type").and_then(Json::as_str);
        let taken = match requirement {
            Some("IsRangedCastRequirement") => self.ranged,
            Some("IsMeleeCastRequirement") => !self.ranged,
            _ => false,
        };
        let key = if taken { "mConditionalGameCalculation" } else { "mDefaultGameCalculation" };
        let name = node.get(key).and_then(Json::as_str).ok_or_else(|| format!("conditional without {key}"))?;
        self.named(name, depth + 1)
    }

    fn calculation(&self, node: &Json, depth: u8) -> Result<Formula, String> {
        match kind(node) {
            "GameCalculationModified" => {
                let name = node.get("mModifiedGameCalculation").and_then(Json::as_str).ok_or("nothing to modify")?;
                let inner = self.named(name, depth + 1)?;
                self.multiplied(inner, node, "mMultiplier", depth)
            }
            "GameCalculationConditional" => self.conditional(node, depth),
            // `{e9a3c91d}` is the game's calculation with another figure for ranged owners.
            "GameCalculation" | "{e9a3c91d}" => {
                let parts = node.get("mFormulaParts").ok_or("calculation without parts")?;
                let sum = self.multiplied(self.sum(parts, depth)?, node, "mMultiplier", depth)?;
                if self.ranged {
                    self.multiplied(sum, node, "mRangedMultiplier", depth)
                } else {
                    Ok(sum)
                }
            }
            other => Err(format!("unknown calculation {other}")),
        }
    }
}
