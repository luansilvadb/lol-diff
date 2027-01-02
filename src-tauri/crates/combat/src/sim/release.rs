//! What `uses` of one ability do: damage now, damage to come, empowered attacks, control, aid.

use super::blow::{kept, Blow};
use super::constants::MAX_SIDE;
use super::deliver::{gifts, reach, strikes, Dose};
use super::dodge::{dodge, missed};
use super::events::Events;
use super::extras::quieted;
use super::harm::{hold, sent};
use super::ledger::Ledger;
use super::smooth::{paid, refreshed, Bounds};
use super::spread::spread;
use super::status::{apply, mark};
use super::step::Step;
use super::veil::block;
use super::waits::carrying;
use super::{gather, late, on_hit, seek, tether, wall};
use crate::input::ControlKind;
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
    let crowd = cast.crowd(roster.crowd);
    let mut on = match cast.needs {
        None => spread(&step.aim[i], range, cast.area, crowd),
        Some(tag) => spread(&carrying(step, i, tag).1, range, cast.area, crowd),
    };
    if let Some(tag) = cast.seeks {
        events.bearing[c] = seek::turn(step, i, tag, range, &mut on);
    }
    let aimed: f64 = on.iter().sum();
    dodge(step, i, c, uses, &mut on);
    wall::stop(step, i, cast, &mut on);
    if cast.payload.stopped {
        block(step, i, uses, &mut on);
    }
    missed(step, (i, c), aimed, &on);
    on.iter_mut().for_each(|hit| *hit *= uses);

    events.used[c] += uses * cast.casts;
    events.cast_count += uses * cast.casts;
    events.cast(c, cast.casts, (&on, uses));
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
        late::wait(step, (i, c), uses, on, events);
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
    let kept = kept(cast, &step.aim[i], cast.crowd(roster.crowd));
    let blow = Blow::of(&kept).stealing(cast.life_steal);
    let by = cast.by;
    super::gray::start(step, i, c, uses);
    let held = cast.shared.map(|shared| (shared, sent(step, i)));

    let before = drained(step, i, cast);
    // A channel deals its packets shot by shot while it runs, or all of its damage once it is over.
    if cast.at_end {
        gather::begin(step, (i, c), on);
    } else if cast.channel.is_none() {
        strikes(step, i, &payload.now, &on, blow, by);
    }
    let (dt, out) = (step.dt, step.view[i].out);
    let memory = &mut step.board.memory[i].casts[c];
    if let Some(channel) = cast.channel {
        memory.channel = refreshed(memory.channel, channel.seconds, uses, dt);
    }
    memory.empowered += uses * payload.attacks;
    if payload.lasting_seconds > 0.0 {
        memory.lasting = refreshed(memory.lasting, payload.lasting_seconds, uses, dt);
    }
    let mut ticked = Dose {
        uses: 0.0,
        on: [0.0; MAX_SIDE],
        dealt: 0.0,
        found: 1.0 - memory.missed,
    };
    if payload.over_seconds > 0.0 {
        let (part, left) = paid(payload.over_seconds, dt);
        ticked.uses = uses * part;
        ticked.on = on.map(|hit| hit * part);
        // As much as the caster makes of it now, whatever becomes of it later.
        let later = on.map(|hit| hit * (1.0 - part) * out);
        memory.burn((uses - ticked.uses) * out, later, left);
        let over = Blow::STAYS.stealing(cast.life_steal);
        strikes(step, i, &payload.over, &ticked.on, over, by);
    }
    if cast.on_hit > 0.0 {
        let blows = cast.on_hit_at.map_or(on, |at| reach(step, i, at, &on));
        let hits = on_hit::apply(step, i, &blows, cast.on_hit, blow);
        on_hit::note(step, (i, c), events, hits, (&blows, uses));
    }
    let dealt = drained(step, i, cast) - before;
    if let Some((shared, before)) = &held {
        hold(step, i, *shared, before, &on);
    }

    let tethers = cast.tethers.then(|| tether::sent(step, i));
    let quiet = quieted(step, i, c);
    let less = |&(kind, seconds): &(ControlKind, f64)| (kind, seconds * (1.0 - quiet));
    let cut = (quiet > 0.0).then(|| payload.controls.iter().map(less).filter(|c| c.1 > 0.0).collect::<Vec<_>>());
    let controls = cut.as_deref().unwrap_or(&payload.controls);
    apply(step, i, controls, &payload.slows, (&on, uses), by);
    if let Some(before) = &tethers {
        tether::keep(step, (i, c), before);
    }
    mark(step, i, &on);
    if cast.channel.is_none() {
        gifts(
            step,
            i,
            &payload.now,
            cast.pick,
            by,
            Dose { uses, on, dealt, found: ticked.found },
        );
    }
    if payload.over_seconds > 0.0 {
        let owed = step.inbox[i].cost;
        gifts(step, i, &payload.over, cast.pick, by, ticked);
        super::gray::charged(step, i, c, owed);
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

fn close_in<L: Ledger>(step: &mut Step<L>, i: usize, cast: &Cast, uses: f64) {
    let aim = &step.aim[i];
    let towards = &mut step.dash[i];
    for (k, length) in towards.iter_mut().enumerate().take(aim.count) {
        *length += cast.dash * uses * aim.share[k];
    }
}
