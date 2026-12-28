//! Pieces about what one thing opens for another: a key for the others, a count for the rest of
//! the match, full stacks for the attacks, death for a second life.

use gamedata::kit::{Boost, Control, Hit, Mechanic, Slot, State, Term, When};

use super::adjust::time;
use super::find::Sheet;
use super::fixes::gain;
use super::parts::{boosts, controls, count, lasting, many, Taken};
use super::piece::{Gain, Num, Piece, Take};
use super::primed;
use crate::formula::algebra;

fn gained(sheet: &mut Sheet, gains: &[Gain], sign: f64) -> Result<Vec<Boost>, String> {
    let mut found = Vec::new();
    for wanted in gains {
        sheet.covered(wanted.at);
        let mut boost = gain(sheet, *wanted, None)?;
        boost.amount = algebra::scale(boost.amount, sign);
        found.push(boost);
    }
    Ok(found)
}

fn gives(term: &Term) -> bool {
    term.coef.iter().any(|share| *share > 0.0)
}

/// The piece is the condition: what it holds is certain once it applies.
pub fn certain(mut controls: Vec<Control>) -> Vec<Control> {
    controls.iter_mut().for_each(|c| c.conditional = false);
    controls
}

// A hit at its best replaces the key's own instead of adding to it, and goes on saying so.
pub fn standing(sheet: &Sheet, taken: &mut Taken, takes: &[Take]) -> Result<Vec<Hit>, String> {
    let mut found = Vec::new();
    for wanted in takes {
        let best = sheet.hits(*wanted)?.iter().any(|h| h.when == When::AtBest);
        let mut hits = taken.take(sheet, &[*wanted])?;
        if best {
            hits.iter_mut().for_each(|h| h.when = When::AtBest);
        }
        found.extend(hits);
    }
    Ok(found)
}

pub fn build(sheet: &mut Sheet, taken: &mut Taken, piece: Piece) -> Result<Mechanic, String> {
    Ok(match piece {
        Piece::During { slot, seconds, on, hits, controls: wanted, gains, states, cooldown_less } => {
            let states = states.iter().map(|(kind, seconds)| {
                Ok(State { kind: *kind, seconds: seconds.map(|n| time(sheet, n)).transpose()?, within: None })
            });
            let states = states.collect::<Result<Vec<_>, String>>()?;
            let cooldown_less = cooldown_less.map(|(at, name)| sheet.formula(at, name)).transpose()?;
            Mechanic::During {
                slot,
                seconds: seconds.map(|n| time(sheet, n)).transpose()?,
                on: on.to_vec(),
                hits: taken.take(sheet, hits)?,
                controls: certain(controls(sheet, wanted)?),
                boosts: gained(sheet, gains, 1.0)?,
                states,
                cooldown_less: cooldown_less.map(|f| algebra::scale(f, 0.01)),
            }
        }
        Piece::Weaken { slot, seconds, takes } => weaken(sheet, (slot, None), seconds, takes)?,
        Piece::WeakenWith { slot, with, seconds, takes } => weaken(sheet, (slot, Some(with)), seconds, takes)?,
        Piece::Revive { cooldown, health, seconds } => {
            sheet.covered("P");
            // Read as a heal, the value already says what it is a share of.
            let read = taken.take(sheet, &[Take(health.0, health.1)]).ok().and_then(|h| h.into_iter().next());
            Mechanic::Revive {
                cooldown: cooldown.map(|(at, name)| sheet.formula(at, name)).transpose()?,
                health: read.map_or_else(|| sheet.formula(health.0, health.1), |h| Ok(h.formula))?,
                seconds: lasting(sheet, seconds)?,
                exposed: false,
            }
        }
        Piece::Milestone { name, at, slot, hits, controls: wanted, boosts_of, gains, charges, execute_below } => {
            let mut bonuses = boosts(sheet, boosts_of)?;
            bonuses.extend(gained(sheet, gains, 1.0)?);
            bonuses.iter_mut().for_each(|b| b.conditional = false);
            Mechanic::Milestone {
                name: name.to_string(),
                at: many(sheet, Some(at))?.unwrap_or_default(),
                slot,
                hits: standing(sheet, taken, hits)?,
                controls: certain(controls(sheet, wanted)?),
                boosts: bonuses,
                charges: charges.map(|n| count(sheet, n)).transpose()?,
                execute_below: lasting(sheet, execute_below)?.map(|share| algebra::round(share / 100.0)),
            }
        }
        Piece::AtMaxStacks { counted, max, seconds, hits, times } => Mechanic::AtMaxStacks {
            counted: counted.to_vec(),
            max: many(sheet, Some(max))?.unwrap_or(1),
            seconds: sheet.number(seconds)?,
            hits: taken.take(sheet, hits)?,
            times: lasting(sheet, times)?,
        },
        other @ (Piece::Primed { .. }
        | Piece::BuildsUp { .. }
        | Piece::EachOnCooldown { .. }
        | Piece::SpendsCharges { .. }
        | Piece::KeyHaste { .. }
        | Piece::QuickerBy { .. }
        | Piece::SplitsAttack { .. }
        | Piece::SpeedCap { .. }
        | Piece::RevivedBy { .. }
        | Piece::KeepsDamage { .. }) => primed::build(sheet, taken, other)?,
        other => super::rhythm::build(sheet, taken, other)?,
    })
}

fn weaken(
    sheet: &mut Sheet,
    (slot, with): (Slot, Option<Slot>),
    seconds: Num,
    takes: &[Gain],
) -> Result<Mechanic, String> {
    let boosts = gained(sheet, takes, -1.0)?;
    if let Some(gives) = boosts.iter().find(|boost| boost.amount.terms.iter().any(gives)) {
        return Err(format!("what weakens would give the enemy {:?}", gives.stat));
    }
    Ok(Mechanic::Weaken { slot, seconds: time(sheet, seconds)?, boosts, with })
}
