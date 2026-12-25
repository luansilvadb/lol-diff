//! One part of a calculation. A part this code does not know leaves the whole value unresolved.

use gamedata::kit::{Factor, Formula};
use serde_json::Value as Json;

use super::{algebra, level, stat, Calc};

pub fn kind(node: &Json) -> &str {
    node.get("__type").and_then(Json::as_str).unwrap_or("untyped")
}

fn field<'a>(node: &'a Json, key: &str) -> Result<&'a Json, String> {
    node.get(key).ok_or_else(|| format!("{} without {key}", kind(node)))
}

fn name<'a>(node: &'a Json, key: &str) -> Result<&'a str, String> {
    field(node, key)?.as_str().ok_or_else(|| format!("{key} of {} is not a name", kind(node)))
}

fn number(node: &Json, key: &str, missing: f64) -> f64 {
    node.get(key).and_then(Json::as_f64).unwrap_or(missing)
}

fn stacks(node: &Json) -> Result<Formula, String> {
    Ok(algebra::factor(Factor::Stacks(name(node, "mBuffName")?.to_string())))
}

impl Calc<'_> {
    pub fn sum(&self, nodes: &Json, depth: u8) -> Result<Formula, String> {
        let parts = nodes.as_array().ok_or("formula parts that are not a list")?;
        parts.iter().try_fold(Formula::default(), |total, node| Ok(algebra::add(total, self.part(node, depth)?)))
    }

    fn data(&self, data: &str) -> Result<Formula, String> {
        self.value(data).map(algebra::constant)
    }

    fn times(&self, node: &Json, first: &str, second: &str, depth: u8) -> Result<Formula, String> {
        let first = self.part(field(node, first)?, depth)?;
        Ok(algebra::mul(first, self.part(field(node, second)?, depth)?))
    }

    fn by_level(&self, node: &Json) -> Result<Option<Formula>, String> {
        let levels = match kind(node) {
            "ByCharLevelBreakpointsCalculationPart" => level::breakpoints(node),
            "ByCharLevelInterpolationCalculationPart" => level::interpolation(node),
            "ByCharLevelFormulaCalculationPart" => level::listed(node).ok_or("no value per level")?,
            // A curve whose two ends are data values.
            "{ee18a47b}" => {
                let start = self.value(name(node, "StartDataValue")?)?;
                level::between(start, self.value(name(node, "EndDataValue")?)?, false, true)
            }
            _ => return Ok(None),
        };
        Ok(Some(algebra::curve(levels)))
    }

    pub fn part(&self, node: &Json, depth: u8) -> Result<Formula, String> {
        if let Some(curve) = self.by_level(node)? {
            return Ok(curve);
        }
        Ok(match kind(node) {
            "NumberCalculationPart" => algebra::constant(number(node, "mNumber", 0.0)),
            "NamedDataValueCalculationPart" => self.data(name(node, "mDataValue")?)?,
            "StatByNamedDataValueCalculationPart" => {
                algebra::mul(stat::unit(node)?, self.data(name(node, "mDataValue")?)?)
            }
            // The game leaves out a coefficient of 1.
            "StatByCoefficientCalculationPart" => algebra::scale(stat::unit(node)?, number(node, "mCoefficient", 1.0)),
            "StatBySubPartCalculationPart" => {
                algebra::mul(stat::unit(node)?, self.part(field(node, "mSubpart")?, depth)?)
            }
            "AbilityResourceByCoefficientCalculationPart" => {
                algebra::scale(stat::mana(node), number(node, "mCoefficient", 1.0))
            }
            "SumOfSubPartsCalculationPart" => self.sum(field(node, "mSubparts")?, depth)?,
            "ProductOfSubPartsCalculationPart" => self.times(node, "mPart1", "mPart2", depth)?,
            "ClampSubPartsCalculationPart" => {
                let limit = |key: &str| node.get(key).and_then(Json::as_f64);
                algebra::clamp(self.sum(field(node, "mSubparts")?, depth)?, limit("mFloor"), limit("mCeiling"))
            }
            "BuffCounterByCoefficientCalculationPart" => {
                algebra::scale(stacks(node)?, number(node, "mCoefficient", 1.0))
            }
            "BuffCounterByNamedDataValueCalculationPart" => {
                algebra::mul(stacks(node)?, self.data(name(node, "mDataValue")?)?)
            }
            "EffectValueCalculationPart" => {
                let index = number(node, "mEffectIndex", 0.0) as usize;
                let value = self.record.effect(index).ok_or_else(|| format!("no effect amount {index}"))?;
                algebra::constant(value)
            }
            // Another calculation of the same record.
            "{f3cbe7b2}" => self.named(name(node, "mSpellCalculationKey")?, depth + 1)?,
            other => return Err(format!("unknown calculation part {other}")),
        })
    }
}
