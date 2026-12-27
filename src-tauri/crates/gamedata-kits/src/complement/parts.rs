//! The pieces' smaller readings: counts, times, bonuses and controls, and the hits they take.

use gamedata::kit::{Boost, Control, ControlKind, Hit, Timing, When};

use super::find::{base, Sheet};
use super::fixes::{ability, gain};
use super::piece::{At, Gain, Num, Take};

/// What the pieces took out of the abilities, removed once all of them have read it.
#[derive(Default)]
pub struct Taken {
    pub hits: Vec<Take>,
}

impl Taken {
    pub fn take(&mut self, sheet: &Sheet, takes: &[Take]) -> Result<Vec<Hit>, String> {
        let mut found = Vec::new();
        for t in takes {
            found.extend(sheet.hits(*t)?);
        }
        for hit in &mut found {
            // What wants an ally, or more than one enemy, still does in the mechanic.
            if !matches!(hit.when, When::WithAlly | When::PerExtra) {
                hit.when = When::Always;
            }
            if matches!(hit.timing, Timing::NextAttack | Timing::PerAttack | Timing::PerStack) {
                hit.timing = Timing::Instant;
            }
        }
        self.hits.extend_from_slice(takes);
        Ok(found)
    }

    /// The hits of a key that come a while after it. Where the tooltip writes one twice, the first is
    /// what the key does when it lands, and stays there.
    pub fn after_the_first(&mut self, sheet: &mut Sheet, takes: &[Take]) -> Result<Vec<Hit>, String> {
        let mut found = Vec::new();
        for take in takes {
            let mut more = sheet.hits(*take)?;
            let repeats = more.first().is_some_and(|first| first.count > 1.0);
            if more.len() == 1 && !repeats {
                found.extend(self.take(sheet, &[*take])?);
                continue;
            }
            // A heal and a damage of one name are no repetition of each other: both go.
            let kind = more.first().map(|first| first.kind);
            if !repeats && more.iter().any(|hit| Some(hit.kind) != kind) {
                found.extend(self.take(sheet, &[*take])?);
                continue;
            }
            let Take(at, name) = *take;
            let mut seen = false;
            ability(sheet, at)?.hits.retain_mut(|hit| {
                let same = base(&hit.source) == name;
                let first = same && !std::mem::replace(&mut seen, true);
                if first {
                    hit.count = 1.0;
                }
                first || !same
            });
            match more.first_mut() {
                Some(first) if repeats => first.count -= 1.0,
                _ => drop(more.remove(0)),
            }
            found.extend(more);
        }
        Ok(found)
    }
}

pub fn boosts(sheet: &mut Sheet, at: Option<At>) -> Result<Vec<Boost>, String> {
    let Some(at) = at else { return Ok(Vec::new()) };
    sheet.covered(at);
    let found = std::mem::take(&mut ability(sheet, at)?.boosts);
    if found.is_empty() {
        return Err(format!("no boosts in {at}"));
    }
    Ok(found)
}

pub fn controls(sheet: &mut Sheet, wanted: &[(At, ControlKind)]) -> Result<Vec<Control>, String> {
    let mut found = Vec::new();
    for (at, kind) in wanted {
        sheet.covered(at);
        let ability = ability(sheet, at)?;
        let i = ability.controls.iter().position(|c| c.kind == *kind);
        found.push(ability.controls.remove(i.ok_or_else(|| format!("no {kind:?} in {at}"))?));
    }
    Ok(found)
}

pub fn count(sheet: &Sheet, num: Num) -> Result<u8, String> {
    Ok(sheet.number(num)?.round().clamp(0.0, 255.0) as u8)
}

pub fn many(sheet: &Sheet, num: Option<Num>) -> Result<Option<u16>, String> {
    num.map(|n| sheet.number(n).map(|v| v.round().clamp(0.0, 65535.0) as u16)).transpose()
}

pub fn lasting(sheet: &Sheet, seconds: Option<Num>) -> Result<Option<f64>, String> {
    seconds.map(|n| sheet.number(n)).transpose()
}

pub fn stacking(sheet: &mut Sheet, seconds: f64, boosts_of: Option<At>, gains: &[Gain]) -> Result<Vec<Boost>, String> {
    let mut found = boosts(sheet, boosts_of)?;
    // Holding the stack is the condition and the time: the first figure of each stat is certain,
    // and only another one for the same stat stays apart.
    let plain: Vec<_> = found.iter().filter(|b| !b.conditional).map(|b| b.stat).collect();
    let mut seen = plain;
    for boost in &mut found {
        if !seen.contains(&boost.stat) {
            boost.conditional = false;
            seen.push(boost.stat);
        }
    }
    for wanted in gains {
        sheet.covered(wanted.at);
        found.push(gain(sheet, *wanted, Some(seconds))?);
    }
    Ok(found)
}
