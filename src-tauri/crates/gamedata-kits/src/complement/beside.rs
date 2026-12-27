//! Pieces about who else is there: enemies beside the target, a target on its own, a crowd around the
//! champion.

use gamedata::kit::{Control, ControlKind, Hit, Mechanic, When};

use super::find::Sheet;
use super::fixes::ability;
use super::mechanics::Taken;
use super::parts::count;
use super::piece::{At, Num, Piece};
use crate::formula::algebra;

pub fn build(sheet: &mut Sheet, taken: &mut Taken, piece: Piece) -> Result<Mechanic, String> {
    Ok(match piece {
        Piece::Spreads { on, every, cooldown, over, from, also, only, controls } => {
            let mut hits = Vec::new();
            for take in also.iter().chain(only) {
                hits.extend(theirs(sheet.hits(*take)?));
            }
            // They land on those beside it as surely as the key on its target.
            hits.iter_mut().filter(|hit| hit.when == When::IfCondition).for_each(|hit| hit.when = When::Always);
            // Read once more, for the ability to lose them.
            taken.take(sheet, only)?;
            Mechanic::Spreads {
                on: on.to_vec(),
                every: count(sheet, every)?,
                cooldown: cooldown.map(|(at, name)| sheet.formula(at, name)).transpose()?,
                over,
                from: from.map(|(name, at)| Ok::<_, String>((name.to_string(), whole(sheet, at)?))).transpose()?,
                hits,
                controls: shared(sheet, controls)?,
            }
        }
        Piece::OnLone { on, within, more } => {
            Mechanic::OnLone { on: on.to_vec(), within: sheet.number(within)?, hits: taken.take(sheet, more)? }
        }
        Piece::KeepsMore { slot, share, over, within, seconds } => {
            let ordinary = algebra::scale(sheet.formula(over.0, over.1)?, -0.01);
            Mechanic::KeepsMore {
                slot,
                share: algebra::add(algebra::scale(sheet.formula(share.0, share.1)?, 0.01), ordinary),
                within: sheet.number(within)?,
                seconds: sheet.number(seconds)?,
            }
        }
        other => super::evolve::build(sheet, taken, other)?,
    })
}

fn whole(sheet: &Sheet, count: Num) -> Result<u16, String> {
    Ok(sheet.number(count)?.round().clamp(0.0, 65535.0) as u16)
}

/// Of a value the tooltip shows twice, for the target and for whoever else is hit, the second.
fn theirs(found: Vec<Hit>) -> Vec<Hit> {
    let (second, first): (Vec<_>, Vec<_>) = found.into_iter().partition(|hit| hit.when == When::IfCondition);
    if second.is_empty() {
        first
    } else {
        second
    }
}

/// Those controls of the keys, which go on holding the target.
fn shared(sheet: &mut Sheet, wanted: &[(At, ControlKind)]) -> Result<Vec<Control>, String> {
    let mut found = Vec::new();
    for (at, kind) in wanted {
        let held = ability(sheet, at)?.controls.iter().find(|control| control.kind == *kind);
        let held = held.ok_or_else(|| format!("no {kind:?} in {at}"))?;
        found.push(Control { conditional: false, ..held.clone() });
    }
    Ok(found)
}
