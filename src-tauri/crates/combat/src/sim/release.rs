//! What `uses` of one ability do: damage now, damage to come, empowered attacks, control, aid.

use super::blow::Blow;
use super::casting::carrying;
use super::constants::MAX_SIDE;
use super::deliver::{gifts, reach, strikes, Dose};
use super::dodge::dodge;
use super::events::Events;
use super::harm::{hold, sent};
use super::inbox::Grant;
use super::ledger::Ledger;
use super::smooth::{covered, refreshed, Bounds};
use super::spread::spread;
use super::status::{apply, mark};
use super::step::Step;
use super::{late, on_hit};
use crate::model::cast::Cast;

/// A cast by key: whom it reaches is decided here, and spell shields stand in its way.
pub(crate) fn release<L: Ledger>(
    step: &mut Step<L>,
    i: usize,
    c: usize,
    uses: f64,
    events: &mut Events,
) {
    let roster = step.roster;
    let cast = &roster.units[i].casts[c];
    let range = cast.range + step.view[i].range;
    let mut on = match cast.needs {
        None => spread(&step.aim[i], range, cast.area, roster.crowd),
        Some(tag) => spread(&carrying(step, i, tag), range, cast.area, roster.crowd),
    };
    dodge(step, i, c, uses, &mut on);
    if cast.payload.stopped {
        block(step, i, uses, &mut on);
    }
    on.iter_mut().for_each(|hit| *hit *= uses);

    events.used[c] += uses * cast.casts;
    events.cast_count += uses * cast.casts;
    for (landed, hit) in events.casts[c].iter_mut().zip(on) {
        *landed += hit * cast.casts;
    }
    // What only helps its caster finds enemies too, and does not hit them.
    if cast.on_hit > 0.0 || cast.payload.lands {
        for (hits, hit) in events.hits.iter_mut().zip(on) {
            *hits += hit * cast.casts;
        }
        events.hitting += on.iter().sum::<f64>().at_most(uses) * cast.casts;
    }
    deliver(step, (i, c), uses, on, Some(events));
}

/// Everything `uses` of slot `c` put on the fight, `on[k]` of them on enemy `k`, now or once it had
/// the time to land.
pub(crate) fn deliver<L: Ledger>(
    step: &mut Step<L>,
    (i, c): (usize, usize),
    uses: f64,
    on: [f64; MAX_SIDE],
    events: Option<&mut Events>,
) {
    let cast = &step.roster.units[i].casts[c];
    if cast.dash > 0.0 {
        close_in(step, i, cast, uses);
    }
    if cast.lands_after > 0.0 {
        late::wait(step, (i, c), cast.lands_after, uses, on);
    } else {
        land(step, (i, c), uses, on, events);
    }
}

pub(crate) fn land<L: Ledger>(
    step: &mut Step<L>,
    (i, c): (usize, usize),
    uses: f64,
    on: [f64; MAX_SIDE],
    events: Option<&mut Events>,
) {
    let roster = step.roster;
    let cast = &roster.units[i].casts[c];
    let payload = &cast.payload;
    let (by, blow) = (cast.by, Blow::of(cast));
    let held = cast.shared.map(|shared| (shared, sent(step, i)));

    let before = drained(step, i, cast);
    // A channel deals its packets shot by shot while it runs.
    if cast.channel.is_none() {
        strikes(step, i, &payload.now, &on, blow, by);
    }
    let (dt, out) = (step.dt, step.view[i].out);
    let memory = &mut step.board.memory[i].casts[c];
    if let Some(channel) = cast.channel {
        memory.channel = refreshed(memory.channel, channel.seconds, uses);
    }
    memory.empowered += uses * payload.attacks;
    if payload.lasting_seconds > 0.0 {
        memory.lasting = refreshed(memory.lasting, payload.lasting_seconds, uses);
    }
    let mut ticked = Dose {
        uses: 0.0,
        on: [0.0; MAX_SIDE],
        dealt: 0.0,
    };
    if payload.over_seconds > 0.0 {
        // Uses spread over the step have, on average, ticked for half of it already.
        let part = (0.5 * dt / payload.over_seconds).at_most(1.0);
        ticked.uses = uses * part;
        ticked.on = on.map(|hit| hit * part);
        // As much as the caster makes of it now, whatever becomes of it later.
        let later = on.map(|hit| hit * (1.0 - part) * out);
        memory.burn((uses - ticked.uses) * out, later, payload.over_seconds);
        strikes(step, i, &payload.over, &ticked.on, Blow::STAYS, by);
    }
    if cast.on_hit > 0.0 {
        let blows = cast.on_hit_at.map_or(on, |at| reach(step, i, at, &on));
        let hits = on_hit::apply(step, i, &blows, cast.on_hit, blow);
        on_hit::note(step, (i, c), events, hits);
    }
    let dealt = drained(step, i, cast) - before;
    if let Some((shared, before)) = &held {
        hold(step, i, *shared, before, &on);
    }

    apply(step, i, &payload.controls, &payload.slows, (&on, uses), by);
    mark(step, i, &on);
    if cast.channel.is_none() {
        gifts(
            step,
            i,
            &payload.now,
            cast.pick,
            by,
            Dose { uses, on, dealt },
        );
    }
    if payload.over_seconds > 0.0 {
        gifts(step, i, &payload.over, cast.pick, by, ticked);
    }
}

/// `dealt_by` for what heals by the damage behind it; nothing else needs it added up.
pub(crate) fn drained<L: Ledger>(step: &Step<L>, i: usize, cast: &Cast) -> f64 {
    if cast.drains {
        dealt_by(step, i)
    } else {
        0.0
    }
}

/// Damage sent out by `i` so far this step.
pub(crate) fn dealt_by<L: Ledger>(step: &Step<L>, i: usize) -> f64 {
    let local = step.roster.local(i);
    step.roster
        .foes(i)
        .map(|j| step.inbox[j].damage[local])
        .sum()
}

/// A spell shield takes the hit, and everything it carries, off whoever holds one.
fn block<L: Ledger>(step: &mut Step<L>, i: usize, uses: f64, on: &mut [f64; MAX_SIDE]) {
    let aim = &step.aim[i];
    let dt = step.dt;
    for (k, hit) in on.iter_mut().enumerate().take(aim.count) {
        let to = aim.first + k;
        let state = &step.board.state[to];
        let shield = state.spell_shield + state.veil * covered(state.veil_left, dt);
        let landing = *hit * uses;
        if shield > 0.0 && landing > 0.0 {
            let blocked = shield.at_most(landing);
            *hit *= 1.0 - blocked / landing;
            step.grants.push(Grant::Blocked { to, times: blocked });
        }
    }
}

fn close_in<L: Ledger>(step: &mut Step<L>, i: usize, cast: &Cast, uses: f64) {
    let aim = &step.aim[i];
    let towards = &mut step.dash[i];
    for (k, length) in towards.iter_mut().enumerate().take(aim.count) {
        *length += cast.dash * uses * aim.share[k];
    }
}
