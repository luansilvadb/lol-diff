//! A piece that says how a champion works, filled with the game's numbers. The hits it takes
//! leave their ability: the piece now says when they land.

use gamedata::kit::Mechanic;

use super::find::Sheet;
use super::growth;
use super::parts::{boosts, controls, count, lasting, many, stacking};
use super::piece::{Num, Piece};
use super::{spends, swaps, unlocks};
use crate::formula::algebra;

pub use super::parts::Taken;

pub fn build(sheet: &mut Sheet, taken: &mut Taken, piece: Piece) -> Result<Mechanic, String> {
    Ok(match piece {
        Piece::Fix(_) => return Err("a fix is no mechanic".to_string()),
        Piece::EveryNth { counted, every, hits, per_stack, controls: wanted } => Mechanic::EveryNth {
            counted: counted.to_vec(),
            every: count(sheet, every)?,
            hits: taken.take(sheet, hits)?,
            per_stack: taken.take(sheet, per_stack)?,
            controls: controls(sheet, wanted)?,
            boosts: Vec::new(),
            per_attack: None,
            target_wait: None,
            attack_in: None,
        },
        Piece::ChargedMarks { counted, every, one_in, controls: wanted } => Mechanic::EveryNth {
            counted: counted.to_vec(),
            every: count(sheet, every)?,
            hits: Vec::new(),
            per_stack: Vec::new(),
            controls: controls(sheet, wanted)?,
            boosts: Vec::new(),
            per_attack: None,
            target_wait: None,
            attack_in: Some(count(sheet, one_in)?),
        },
        Piece::Stored { counted, release, max, seconds, while_held, first, each, at_max } => Mechanic::Stored {
            counted: counted.to_vec(),
            release,
            max: many(sheet, max)?,
            seconds: lasting(sheet, seconds)?,
            while_held: taken.take(sheet, while_held)?,
            first: taken.take(sheet, first)?,
            each: taken.take(sheet, each)?,
            at_max: boosts(sheet, at_max)?,
            further: None,
        },
        Piece::Boomerang { slot, held, flight } => {
            Mechanic::Boomerang { slot, held: count(sheet, held)?, flight_seconds: sheet.number(flight)? }
        }
        Piece::AfterCast { seconds, hits } => Mechanic::AfterCast {
            seconds: lasting(sheet, seconds)?,
            hits: taken.take(sheet, hits)?,
            controls: Vec::new(),
        },
        Piece::Mark { applied, spent, seconds, hits } => Mechanic::Mark {
            applied: applied.to_vec(),
            spent: spent.to_vec(),
            seconds: lasting(sheet, seconds)?,
            hits: taken.take(sheet, hits)?,
            controls: Vec::new(),
        },
        // The first cast keeps its hits on the ability; the piece says what the next ones deal.
        Piece::Recast { slot, times, seconds, hits } => {
            let mut found = Vec::new();
            for t in hits {
                found.extend(sheet.hits(*t)?);
                sheet.covered(t.0);
            }
            Mechanic::Recast { slot, times: count(sheet, times)?, seconds: lasting(sheet, seconds)?, hits: found }
        }
        Piece::RapidFire { slot, per_second, seconds, on_hit_share, replaces, total } => Mechanic::RapidFire {
            slot,
            per_second: sheet.number(per_second)?,
            seconds: sheet.number(seconds)?,
            on_hit_share: on_hit_share.map(|n| sheet.number(n)).transpose()?.unwrap_or(0.0),
            replaces_attacks: replaces,
            total: total.map(|(at, name)| sheet.formula(at, name)).transpose()?,
        },
        Piece::Execute { slot, below } => {
            Mechanic::Execute { slot, below: algebra::scale(sheet.formula(below.0, below.1)?, 0.01) }
        }
        Piece::Stacking { counted, max, seconds, boosts_of, gains } => {
            let seconds = sheet.number(seconds)?;
            Mechanic::Stacking {
                counted: counted.to_vec(),
                max: many(sheet, Some(max))?.unwrap_or(1),
                seconds,
                boosts: stacking(sheet, seconds, boosts_of, gains)?,
                toward: None,
            }
        }
        Piece::StackingToward { slot, max, seconds, boosts_of } => {
            let seconds = sheet.number(seconds)?;
            Mechanic::Stacking {
                counted: vec![gamedata::kit::Trigger::Cast(slot)],
                max: many(sheet, Some(max))?.unwrap_or(1),
                seconds,
                boosts: stacking(sheet, seconds, boosts_of, &[])?,
                toward: Some(slot),
            }
        }
        Piece::Proxy { slot, max, seconds, interval, hits, replaces } => {
            let (max, seconds) = (count(sheet, max)?, lasting(sheet, seconds)?);
            let interval = lasting(sheet, interval)?;
            let hits = taken.take(sheet, hits)?;
            Mechanic::Proxy {
                slot,
                max,
                seconds,
                hits,
                replaces_attacks: replaces,
                interval,
                further: None,
                on_hit_share: None,
            }
        }
        // The copy leaves the ability's own hits alone.
        Piece::Echo { slot, copied, seconds, hits } => {
            let mut found = Vec::new();
            for t in hits {
                found.extend(sheet.hits(*t)?);
            }
            Mechanic::Echo { slot, copied: copied.to_vec(), seconds: sheet.number(seconds)?, hits: found }
        }
        Piece::Magazine { shots, reload, last } => Mechanic::Magazine {
            shots: count(sheet, shots)?,
            reload_seconds: lasting(sheet, reload)?,
            last: taken.take(sheet, last)?,
        },
        Piece::AttackIs { hits } => Mechanic::AttackIs { hits: taken.take(sheet, hits)? },
        Piece::OnCooldown { counted, cooldown, hits } => {
            let cooldown = match cooldown {
                Num::Of(at, name) => sheet.formula(at, name)?,
                other => algebra::constant(sheet.number(other)?),
            };
            let hits = taken.take(sheet, hits)?;
            Mechanic::OnCooldown { counted: counted.to_vec(), cooldown, hits, controls: Vec::new() }
        }
        Piece::WhileReady { slot, hits } => Mechanic::WhileReady { slot, hits: taken.take(sheet, hits)? },
        Piece::Reset { applied, reset, seconds } => {
            Mechanic::Reset { applied: applied.to_vec(), reset, seconds: sheet.number(seconds)? }
        }
        Piece::Gate { slot, counted, count: needed } => {
            Mechanic::Gate { slot, counted: counted.to_vec(), count: count(sheet, needed)? }
        }
        Piece::Empower { counted, every } => {
            Mechanic::Empower { counted: counted.to_vec(), every: count(sheet, every)? }
        }
        other @ Piece::SwapsAttack { .. } => swaps::build(sheet, taken, other)?,
        other @ (Piece::Counter { .. }
        | Piece::CritRule { .. }
        | Piece::Transform { .. }
        | Piece::ChosenForm { .. }
        | Piece::Trophies { .. }
        | Piece::Steal { .. }) => growth::build(sheet, other)?,
        other @ (Piece::CostGrows { .. } | Piece::Restores(_)) => spends::build(sheet, other)?,
        other => unlocks::build(sheet, taken, other)?,
    })
}
