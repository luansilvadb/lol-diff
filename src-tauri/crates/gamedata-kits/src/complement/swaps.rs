//! A key that swaps the basic attack for a second one.

use gamedata::kit::{Formula, Mechanic, Term};

use super::find::{key, Sheet};
use super::parts::{many, stacking, Taken};
use super::piece::Piece;

pub(super) fn build(sheet: &mut Sheet, taken: &mut Taken, piece: Piece) -> Result<Mechanic, String> {
    let Piece::SwapsAttack { at, range, hits, over, slower, max, seconds } = piece else {
        return Err("not a swap of attacks".to_string());
    };
    let seconds = sheet.number(seconds)?;
    let coef = sheet.abilities.get(sheet.index(at)?).map(|ability| ability.cost.clone()).unwrap_or_default();
    if coef.is_empty() {
        return Err(format!("{at} has no cost for its attacks"));
    }
    let cost = Formula { terms: vec![Term { coef, level: Vec::new(), factors: Vec::new() }], ..Formula::default() };
    Ok(Mechanic::SwapsAttack {
        slot: key(at).ok_or_else(|| format!("{at} is no key"))?,
        range: sheet.formula(at, range)?,
        hits: taken.take(sheet, hits)?,
        over,
        slower: sheet.formula(at, slower)?,
        cost,
        boosts: stacking(sheet, seconds, Some(at), &[])?,
        max: many(sheet, Some(max))?.unwrap_or(1),
        seconds,
    })
}
