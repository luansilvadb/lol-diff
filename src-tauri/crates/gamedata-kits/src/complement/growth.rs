//! Pieces about what changes the champion itself: stacks, critical rules, forms and thefts.

use gamedata::kit::{Boost, Mechanic};

use super::find::Sheet;
use super::parts::{lasting, many, stacking};
use super::piece::{Gain, Num, Piece};
use crate::formula::algebra;

fn or(sheet: &Sheet, value: Option<Num>, plain: f64) -> Result<f64, String> {
    value.map_or(Ok(plain), |n| sheet.number(n))
}

// Bonuses read on an ability, and those the piece names, lasting as long as the piece says.
fn bonuses(
    sheet: &mut Sheet,
    seconds: Option<f64>,
    of: Option<&'static str>,
    gains: &[Gain],
) -> Result<Vec<Boost>, String> {
    let mut found = stacking(sheet, seconds.unwrap_or_default(), of, gains)?;
    let duration = seconds.map(algebra::constant);
    // Holding the stack or the form is the condition; the bonus itself is certain.
    found.iter_mut().for_each(|b| (b.duration, b.conditional) = (duration.clone(), false));
    Ok(found)
}

pub fn build(sheet: &mut Sheet, piece: Piece) -> Result<Mechanic, String> {
    Ok(match piece {
        Piece::Counter { name, per, max, boosts_of, gains, .. } => Mechanic::Counter {
            name: name.to_string(),
            per: per.to_vec(),
            max: many(sheet, max)?,
            boosts: bonuses(sheet, None, boosts_of, gains)?,
        },
        Piece::CritRule { chance, damage, excess_to_attack_damage, excess_to_life_steal } => Mechanic::CritRule {
            chance: or(sheet, chance, 1.0)?,
            damage: or(sheet, damage, 1.0)?,
            excess_to_attack_damage: or(sheet, excess_to_attack_damage, 0.0)?,
            excess_to_life_steal: or(sheet, excess_to_life_steal, 0.0)?,
        },
        Piece::Trophies { share, most } => Mechanic::Trophies { share: sheet.number(share)?, most },
        Piece::ChosenForm { sturdy, deadly } => {
            Mechanic::ChosenForm { sturdy: sturdy.to_string(), deadly: deadly.to_string() }
        }
        Piece::Transform { slot, forms, seconds, boosts_of, gains, attack_range } => {
            let seconds = lasting(sheet, seconds)?;
            if let Some(gone) = forms.iter().find(|f| !sheet.abilities.iter().any(|a| a.form.as_deref() == Some(**f))) {
                return Err(format!("no ability of the form {gone}"));
            }
            Mechanic::Transform {
                slot,
                forms: forms.iter().map(|f| f.to_string()).collect(),
                seconds,
                boosts: bonuses(sheet, seconds, boosts_of, gains)?,
                attack_range: lasting(sheet, attack_range)?,
            }
        }
        Piece::Steal { slot, stats, share, seconds } => Mechanic::Steal {
            slot,
            stats: stats.to_vec(),
            share: algebra::round(sheet.number(share)? / 100.0),
            seconds: lasting(sheet, seconds)?,
        },
        other => return Err(format!("{other:?} is built elsewhere")),
    })
}
