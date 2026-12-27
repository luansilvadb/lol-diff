//! Corrections of whom an ability is for: who may dodge it, who gets what it gives, and where it
//! takes the champion.

use gamedata::kit::{BoostStat, Help, LeapTo, StateKind, Whom};

use super::find::{base, Sheet};
use super::fixes::ability;
use super::values::{At, Name, Num};
use crate::sheet::OF_THE_ENEMY;

#[derive(Clone, Copy, Debug)]
pub enum Goes {
    /// An enemy can walk out of it, or cannot, whatever the records say.
    Aimed(At, bool),
    /// Whole width of the line, or radius of the area.
    Width(At, Num),
    /// Who gets the heal or shield of that name.
    To(At, Name, Whom),
    /// The heal or shield of that name only gets so far around the champion, whoever the rest reaches.
    Within(At, Name, Num),
    /// Who gets the state.
    State(At, StateKind, Whom),
    /// Who gets the bonus.
    Boost(At, BoostStat, Whom),
    /// Each use either helps or harms: the same key does one thing to a friend and another to an
    /// enemy.
    Either(At),
    /// A state of the enemy that is there for the whole team, whoever caused it: a control the key waits
    /// for ("Airborne", "Immobilized"), which every one of its kind leaves by itself, or something the
    /// key leaves ("Poisoned").
    Shared(At, Name),
    /// What its dash is good for.
    Leap(At, LeapTo),
    /// Who has its controls lifted.
    Cleanse(At, Whom),
    /// The key puts a wall against projectiles before the allies.
    Screens(At),
}

fn help(sheet: &mut Sheet, at: At, what: String, whom: Whom) -> Result<(), String> {
    let helps = &mut ability(sheet, at)?.helps;
    helps.retain(|help| help.what != what);
    if whom != Whom::Caster {
        helps.push(Help { what, whom, within: None });
    }
    Ok(())
}

pub fn apply(sheet: &mut Sheet, goes: Goes) -> Result<(), String> {
    match goes {
        Goes::Aimed(at, aimed) => ability(sheet, at)?.aimed = aimed,
        Goes::Width(at, width) => {
            let width = sheet.number(width)?;
            ability(sheet, at)?.width = Some(width);
        }
        Goes::To(at, name, whom) => {
            let mut sources: Vec<String> = ability(sheet, at)?.hits.iter().map(|hit| hit.source.clone()).collect();
            sources.retain(|source| base(source) == name);
            sources.dedup();
            if sources.is_empty() {
                return Err(format!("no hit {name} in {at}"));
            }
            for source in sources {
                help(sheet, at, source, whom)?;
            }
        }
        Goes::Within(at, name, radius) => {
            let radius = sheet.number(radius)?;
            let helps = &mut ability(sheet, at)?.helps;
            let found = helps.iter_mut().find(|help| base(&help.what) == name);
            found.ok_or_else(|| format!("{name} of {at} goes to nobody else"))?.within = Some(radius);
        }
        Goes::State(at, kind, whom) => {
            if !ability(sheet, at)?.states.iter().any(|state| state.kind == kind) {
                return Err(format!("no state {kind:?} in {at}"));
            }
            help(sheet, at, format!("{kind:?}"), whom)?;
        }
        Goes::Boost(at, stat, whom) => {
            if !ability(sheet, at)?.boosts.iter().any(|boost| boost.stat == stat) {
                return Err(format!("no boost {stat:?} in {at}"));
            }
            help(sheet, at, format!("{stat:?}"), whom)?;
        }
        Goes::Shared(_, state) if !OF_THE_ENEMY.contains(&state) => return Err(format!("no team shares {state}")),
        Goes::Shared(at, state) => help(sheet, at, state.to_string(), Whom::Team)?,
        Goes::Either(at) => ability(sheet, at)?.either = true,
        Goes::Cleanse(at, whom) => help(sheet, at, "Cleanse".to_string(), whom)?,
        Goes::Screens(at) => help(sheet, at, "Screen".to_string(), Whom::OtherAllies)?,
        Goes::Leap(at, to) => {
            let found = ability(sheet, at)?.dash.as_mut();
            found.ok_or_else(|| format!("no dash in {at}"))?.to = to;
        }
    }
    Ok(())
}
