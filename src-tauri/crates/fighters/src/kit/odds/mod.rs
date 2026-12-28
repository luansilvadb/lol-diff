//! What an ability does only sometimes: against a wall, with the middle of its area, after another
//! key. It counts for what an ordinary player gets out of it on average, never whole and never for
//! nothing, by the kind of thing it needs. Worked out once, as the sheets are loaded.

mod dealt;
mod parts;

use gamedata::kit::{Ability, Boost, Circumstance as On, Control, ControlKind, Kit, Mechanic, State, Shred, SHRED};

use crate::context::{ordinary, Ctx};
use crate::guess;
use crate::left_out::{LeftOut, Why};
use parts::{joined, plain, share};

/// How often each kind of thing happens, or how much of the way to its best it goes.
pub(super) fn often(on: On) -> f64 {
    match on {
        On::Wall => guess::AGAINST_A_WALL,
        On::ChosenWall => guess::AGAINST_A_CHOSEN_WALL,
        On::Spot => guess::ON_THE_BEST_SPOT,
        On::Far => guess::OF_THE_WAY,
        On::Combo => guess::AFTER_ANOTHER_KEY,
        On::Stance => guess::IN_THE_BEST_STATE,
        On::Struck => guess::STRUCK_MEANWHILE,
        On::Unseen => guess::OUT_OF_HIDING,
        On::Behind => guess::FROM_BEHIND,
        On::Another => guess::ANOTHER_BESIDE,
        On::WallOrAnother => 1.0 - (1.0 - guess::AGAINST_A_WALL) * (1.0 - guess::ANOTHER_BESIDE),
        On::Low => guess::WITH_LITTLE_HEALTH,
        On::BonusArmor => {
            let enemy = ordinary();
            (enemy.armor - enemy.base_armor) / enemy.armor
        }
        On::Among { have, of } => f64::from(have) / f64::from(of.max(1)),
    }
}

/// `kit` with each part that depends on something worth what it comes to on average.
pub(crate) fn settled(mut kit: Kit) -> Kit {
    let repeats = kit.mechanics.iter().any(|mechanic| matches!(mechanic, Mechanic::Empower { .. }));
    for ability in kit.abilities.iter_mut().filter(|ability| !ability.depends.is_empty()) {
        let named = named(ability);
        let whole = if repeats { following(ability) } else { Vec::new() };
        dealt::settle(&mut ability.hits, &named);
        for (what, times) in &named {
            controls(&mut ability.controls, what, *times);
            boosts(&mut ability.boosts, what, *times);
            states(&mut ability.states, what, *times);
            shreds(&mut ability.shreds, what, *times);
        }
        ability.controls.extend(whole);
    }
    kit
}

/// What waits for another key, as the sheet has it. Whoever does an ability again follows its own
/// first cast, and takes it whole from here: still conditional, so the key itself does not.
fn following(ability: &Ability) -> Vec<Control> {
    let combo = |kind: &str| {
        ability.depends.iter().any(|part| part.what == kind && part.on == On::Combo && !part.unless)
    };
    let waits = |control: &&Control| control.conditional && combo(&format!("{:?}", control.kind));
    ability.controls.iter().filter(waits).cloned().collect()
}

/// Writes down what is there on such a guess.
pub(super) fn told(ctx: &Ctx, kit: &Kit) {
    for ability in &kit.abilities {
        for (what, times) in named(ability) {
            ctx.note(|| LeftOut::new(format!("{:?}", ability.slot), format!("how often {what}"), Why::Guessed, times));
        }
    }
}

/// Each thing that depends on something, once, and how often it is there.
fn named(ability: &Ability) -> Vec<(String, f64)> {
    let mut out: Vec<(String, f64)> = Vec::new();
    for (at, part) in ability.depends.iter().enumerate() {
        // Two raises of one stat each say what they need: it is one need, not one on top of another.
        if ability.depends[..at].contains(part) {
            continue;
        }
        let times = if part.unless { 1.0 - often(part.on) } else { often(part.on) };
        match out.iter_mut().find(|(what, _)| *what == part.what) {
            Some((_, both)) => *both *= times,
            None => out.push((part.what.clone(), times)),
        }
    }
    out
}

/// A control with a condition is there so many times and holds for that much less on average: the
/// one the sheet holds back, or else the only ones of its kind. Another of that kind on the same key
/// stays as it is. One that grows goes that far.
fn controls(all: &mut [Control], what: &str, times: f64) {
    let mine = |control: &Control| format!("{:?}", control.kind) == what;
    if let Some(grows) = all.iter_mut().find(|control| mine(control) && control.longest.is_some()) {
        if let Some(longest) = grows.longest.take() {
            grows.duration = joined(share(&grows.duration, 1.0 - times), share(&longest, times));
        }
        return;
    }
    let held_back = all.iter().any(|control| mine(control) && control.conditional);
    let ordinary = all.iter().any(|control| mine(control) && !control.conditional);
    if what == "Stun" && !(held_back && ordinary) && all.iter().any(mine) {
        dragged_without(all, 1.0 - times);
    }
    for control in all.iter_mut().filter(|control| mine(control) && control.conditional == held_back) {
        control.duration = share(&seconds(control), times);
        control.conditional = false;
    }
}

/// A drag with no time happens within the stun of its key (`control::held`). A stun that is only
/// sometimes there does not take its place the rest of the times.
fn dragged_without(all: &mut [Control], times: f64) {
    let untimed = |drag: &&mut Control| {
        drag.kind == ControlKind::Pull && !drag.conditional && drag.duration.terms.is_empty()
    };
    for drag in all.iter_mut().filter(untimed) {
        drag.duration = share(&seconds(drag), times);
    }
}

/// A flight the sheet gives no time for takes what any does.
fn seconds(control: &Control) -> gamedata::kit::Formula {
    let thrown = matches!(control.kind, ControlKind::KnockUp | ControlKind::KnockBack | ControlKind::Pull);
    if thrown && control.duration.terms.is_empty() {
        return plain(guess::DISPLACED_SECONDS);
    }
    control.duration.clone()
}

/// The same for what is raised, by how much instead of for how long. A raise held back is the same
/// one at its best, so the ordinary one is there the rest of the times. The best of a raise lasts
/// as that one does: with a doubled one that has no end, a raise of the same stat for some seconds
/// is another and keeps its own weight.
fn boosts(all: &mut [Boost], what: &str, times: f64) {
    let mine = |boost: &Boost| format!("{:?}", boost.stat) == what;
    // `true` when any of those held back has no end.
    let best = all.iter().filter(|boost| mine(boost) && boost.conditional).map(|boost| boost.duration.is_none()).max();
    let meant = |boost: &Boost| mine(boost) && best.is_none_or(|no_end| boost.duration.is_none() == no_end);
    for boost in all.iter_mut().filter(|boost| meant(boost)) {
        let there = if best.is_some() && !boost.conditional { 1.0 - times } else { times };
        boost.amount = share(&boost.amount, there);
        boost.conditional = false;
    }
}

/// A state the sheet gives no time for counts for nothing as it is.
fn states(all: &mut [State], what: &str, times: f64) {
    for state in all.iter_mut().filter(|state| format!("{:?}", state.kind) == what) {
        state.seconds = state.seconds.as_ref().map(|seconds| share(seconds, times));
    }
}

/// The same for what it cuts of the target's resistances, by how much.
fn shreds(all: &mut [Shred], what: &str, times: f64) {
    if what != SHRED {
        return;
    }
    for shred in all {
        let cuts = [&mut shred.armor, &mut shred.magic_resist];
        cuts.into_iter().flatten().for_each(|cut| *cut = share(cut, times));
    }
}
