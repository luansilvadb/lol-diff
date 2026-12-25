//! What `uses` of one ability do: damage now, damage to come, empowered attacks, control, aid.

use super::aid::give;
use super::constants::MAX_SIDE;
use super::events::Events;
use super::inbox::Grant;
use super::ledger::Ledger;
use super::smooth::refreshed;
use super::spread::spread;
use super::status::{apply, mark};
use super::step::Step;
use crate::model::cast::Cast;
use crate::outcome::Source;

pub(crate) fn release<L: Ledger>(
    step: &mut Step<L>,
    i: usize,
    c: usize,
    uses: f64,
    events: &mut Events,
) {
    let roster = step.roster;
    let cast = &roster.units[i].casts[c];
    let (view, aim) = (step.view[i], step.aim[i]);
    let by = Source::Ability(usize::from(cast.source));
    let mut on = spread(&aim, cast.range + view.range, cast.area);
    block(step, i, uses, &mut on);
    on.iter_mut().for_each(|hit| *hit *= uses);

    events.used[c] += uses * cast.casts;
    events.cast_count += uses * cast.casts;
    for (landed, hit) in events.casts[c].iter_mut().zip(on) {
        *landed += hit * cast.casts;
    }
    if cast.dash > 0.0 {
        close_in(step, i, cast, uses);
    }

    let before = dealt_by(step, i);
    match cast.channel {
        // A channel deals its packets shot by shot while it runs.
        Some(channel) => {
            let memory = &mut step.board.memory[i].casts[c];
            memory.channel = refreshed(memory.channel, channel.seconds, uses);
        }
        None => step.volley(i, &cast.strikes, &on, false, by),
    }
    let memory = &mut step.board.memory[i].casts[c];
    if cast.over_seconds > 0.0 {
        let burning = memory.burning + uses;
        memory.burn_left = (memory.burn_left * memory.burning + cast.over_seconds * uses) / burning;
        // Uses spread over the step have, on average, ticked for half of it already.
        let ticked = uses * (0.5 * step.dt / cast.over_seconds).min(1.0);
        memory.burning = burning - ticked;
        let tick = on.map(|hit| hit * ticked / uses);
        step.volley(i, &cast.over_time, &tick, false, by);
    }
    step.board.memory[i].casts[c].empowered += uses * cast.attacks;
    if cast.on_hit > 0.0 {
        let shared = on.map(|hit| hit * cast.on_hit);
        for (source, hit) in &roster.units[i].offense.on_hit {
            let by = Source::Effect(usize::from(*source));
            step.volley(i, std::slice::from_ref(hit), &shared, false, by);
        }
    }
    let dealt = dealt_by(step, i) - before;

    apply(step, i, &cast.controls, &cast.slows, &on, by);
    mark(step, i, &on);
    for &id in &cast.foe_mods {
        let value = &roster.mods[usize::from(id)].value;
        for (k, &times) in on.iter().enumerate().take(aim.count) {
            if times > 0.0 {
                let to = aim.first + k;
                let user = value.user(&view.live());
                let size = value.on(user, to, step.view[to].missing);
                step.grants.push(Grant::Mod {
                    to,
                    id,
                    size,
                    times,
                });
            }
        }
    }
    give(step, i, cast, uses, dealt);
}

/// Damage sent out by `i` so far this step.
fn dealt_by<L: Ledger>(step: &Step<L>, i: usize) -> f64 {
    let local = step.roster.local(i);
    step.roster
        .foes(i)
        .map(|j| step.inbox[j].damage[local])
        .sum()
}

/// A spell shield takes the hit, and everything it carries, off whoever holds one.
fn block<L: Ledger>(step: &mut Step<L>, i: usize, uses: f64, on: &mut [f64; MAX_SIDE]) {
    let aim = step.aim[i];
    for (k, hit) in on.iter_mut().enumerate().take(aim.count) {
        let to = aim.first + k;
        let shield = step.board.state[to].spell_shield;
        let landing = *hit * uses;
        if shield > 0.0 && landing > 0.0 {
            let blocked = shield.min(landing);
            *hit *= 1.0 - blocked / landing;
            step.grants.push(Grant::Blocked { to, times: blocked });
        }
    }
}

fn close_in<L: Ledger>(step: &mut Step<L>, i: usize, cast: &Cast, uses: f64) {
    let aim = step.aim[i];
    let towards = &mut step.dash[i];
    for (k, length) in towards.iter_mut().enumerate().take(aim.count) {
        *length += cast.dash * uses * aim.share[k];
    }
}
