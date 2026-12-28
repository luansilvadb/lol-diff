//! Pieces about counts that carry more than hits: a wait, a bonus, a weaker share for what comes
//! after the first, a floor of health.

use gamedata::kit::{Boost, Mechanic, Scope, Stat, StatRef};

use super::adjust::time;
use super::find::Sheet;
use super::fixes::gain;
use super::parts::{controls, count, lasting, many, Taken};
use super::piece::{Gain, Num, Piece};
use super::unlocks::certain;
use crate::formula::algebra;

fn gained(sheet: &mut Sheet, gains: &[Gain], lasts: Option<Num>) -> Result<Vec<Boost>, String> {
    let duration = lasts.map(|n| time(sheet, n)).transpose()?;
    let mut found = Vec::new();
    for wanted in gains {
        sheet.covered(wanted.at);
        found.push(Boost { duration: duration.clone(), ..gain(sheet, *wanted, None)? });
    }
    Ok(found)
}

pub fn build(sheet: &mut Sheet, taken: &mut Taken, piece: Piece) -> Result<Mechanic, String> {
    Ok(match piece {
        Piece::Rhythm { counted, per_attack, every, wait, hits, controls: wanted, gains, lasts } => {
            Mechanic::EveryNth {
                counted: counted.to_vec(),
                every: count(sheet, every)?,
                hits: taken.take(sheet, hits)?,
                per_stack: Vec::new(),
                controls: controls(sheet, wanted)?,
                boosts: gained(sheet, gains, lasts)?,
                per_attack: per_attack.map(|n| count(sheet, n)).transpose()?,
                target_wait: wait.map(|(at, name)| sheet.formula(at, name)).transpose()?,
                attack_in: None,
            }
        }
        Piece::Bleed { counted, max, seconds, while_held, further } => Mechanic::Stored {
            counted: counted.to_vec(),
            release: None,
            max: many(sheet, Some(max))?,
            seconds: lasting(sheet, Some(seconds))?,
            while_held: taken.take(sheet, while_held)?,
            first: Vec::new(),
            each: Vec::new(),
            at_max: Vec::new(),
            further: Some(sheet.number(further)?),
        },
        Piece::Summons { slot, max, seconds, interval, hits, replaces, further, on_hit_share } => Mechanic::Proxy {
            slot,
            max: count(sheet, max)?,
            seconds: lasting(sheet, seconds)?,
            hits: taken.take(sheet, hits)?,
            replaces_attacks: replaces,
            interval: lasting(sheet, interval)?,
            further: lasting(sheet, further)?,
            on_hit_share: lasting(sheet, on_hit_share)?,
        },
        Piece::Charged { slot, counted, count: needed, seconds } => {
            let key = format!("{slot:?}");
            if let Some(found) = sheet.abilities.iter_mut().find(|a| a.form.is_none() && format!("{:?}", a.slot) == key)
            {
                found.unresolved.retain(|u| u.what != "cooldown" && u.what != "mechanic");
            }
            Mechanic::Charged {
                slot,
                counted: counted.to_vec(),
                count: count(sheet, needed)?,
                seconds: lasting(sheet, seconds)?,
            }
        }
        Piece::ExecuteUnder { slot, at, health } => {
            sheet.covered(at);
            Mechanic::ExecuteUnder { slot, health: sheet.formula(at, health)? }
        }
        Piece::Lifeline { below, cooldown, hits } => Mechanic::Lifeline {
            below: algebra::round(sheet.number(below)?),
            cooldown: sheet.formula(cooldown.0, cooldown.1)?,
            hits: taken.take(sheet, hits)?,
        },
        Piece::OnHitShare { slot, take, share, times } => {
            // The hit stays where it is; the piece only says how much of on-hit effects it carries.
            let hit = sheet.hits(take)?.into_iter().next().ok_or("no hit")?.source;
            let mut whole = algebra::constant(sheet.number(share)?);
            if let Some((at, name)) = times {
                whole = algebra::mul(whole, sheet.formula(at, name)?);
            }
            Mechanic::OnHitShare { slot, hit, share: whole }
        }
        Piece::Waits { counted, cooldown, hits, controls: wanted } => Mechanic::OnCooldown {
            counted: counted.to_vec(),
            cooldown: sheet.formula(cooldown.0, cooldown.1)?,
            hits: taken.take(sheet, hits)?,
            controls: controls(sheet, wanted)?,
        },
        Piece::Later { slot, seconds, within, hits, controls: wanted } => Mechanic::Later {
            slot,
            seconds: sheet.number(seconds)?,
            within: lasting(sheet, within)?,
            hits: taken.after_the_first(sheet, hits)?,
            controls: certain(controls(sheet, wanted)?),
        },
        Piece::Drain { slot, seconds, on, share } => {
            sheet.covered(share.0);
            Mechanic::Drain {
                slot,
                seconds: seconds.map(|n| time(sheet, n)).transpose()?,
                on: on.to_vec(),
                share: algebra::scale(sheet.formula(share.0, share.1)?, 0.01),
            }
        }
        Piece::TakesLifeSteal { slot, seconds, share } => {
            let steal = StatRef { stat: Stat::LifeSteal, scope: Scope::Total, target: false };
            let share = algebra::scale(sheet.formula(share.0, share.1)?, 0.01);
            let share = algebra::mul(share, algebra::stat(steal, vec![1.0]));
            Mechanic::Drain { slot: Some(slot), seconds: Some(time(sheet, seconds)?), on: Vec::new(), share }
        }
        Piece::DealtAgain { of, share, kind } => {
            Mechanic::DealtAgain { of, share: algebra::scale(sheet.formula(share.0, share.1)?, 0.01), kind }
        }
        Piece::InForm { form, hits, controls: wanted, gains } => Mechanic::InForm {
            form: form.map(str::to_string),
            hits: taken.take(sheet, hits)?,
            controls: controls(sheet, wanted)?,
            boosts: gained(sheet, gains, None)?,
        },
        Piece::BlocksFirst { slot, seconds } => {
            Mechanic::BlocksFirst { slot, seconds: sheet.formula(seconds.0, seconds.1)? }
        }
        Piece::Rebirth { cooldown, seconds } => {
            let whole = StatRef { stat: Stat::Health, scope: Default::default(), target: false };
            Mechanic::Revive {
                cooldown: Some(sheet.formula(cooldown.0, cooldown.1)?),
                health: algebra::stat(whole, vec![1.0]),
                seconds: Some(sheet.number(seconds)?),
                exposed: true,
            }
        }
        Piece::Cleanse { slot, only_slows } => Mechanic::Cleanse { slot, only_slows },
        Piece::Hijack { slot, per_attack_damage, per_bonus_attack_damage } => Mechanic::Hijack {
            slot,
            per_attack_damage: sheet.number(per_attack_damage)?,
            per_bonus_attack_damage: sheet.number(per_bonus_attack_damage)?,
        },
        Piece::Awakens { leaning, slot, cooldown, hits, gains } => Mechanic::Awakens {
            leaning,
            slot,
            cooldown: sheet.formula(cooldown.0, cooldown.1)?,
            hits: taken.take(sheet, hits)?,
            boosts: gained(sheet, gains, None)?,
        },
        Piece::Isolates { slot, seconds } => Mechanic::Isolates { slot, seconds: sheet.formula(seconds.0, seconds.1)? },
        Piece::Shatters { slot, needs } => Mechanic::Shatters { slot, needs },
        Piece::EnemyStasis { slot, seconds } => {
            Mechanic::EnemyStasis { slot, seconds: sheet.formula(seconds.0, seconds.1)? }
        }
        Piece::Building { counted, max, seconds, hits } => Mechanic::Building {
            counted: counted.to_vec(),
            max: many(sheet, max)?,
            seconds: lasting(sheet, seconds)?,
            hits: taken.take(sheet, hits)?,
        },
        other => super::refine::build(sheet, taken, other)?,
    })
}
