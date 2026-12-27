//! How far apart each pair is. Every pair moves on its own, integrated exactly over the step, so
//! nothing overshoots and no one's position depends on whom it happens to be hitting.

use super::aim::Aim;
use super::board::Board;
use super::constants::{HOLD, LEASH, MAX_SIDE, MAX_UNITS, OUTRANGE_BAND, WALK};
use super::roster::Roster;
use super::smooth::{ramp, Bounds};
use super::state::State;
use super::view::View;

/// One side of a pair: where it wants to stand, how fast it moves and how free it is to walk.
#[derive(Clone, Copy, Default)]
struct Walker {
    stance: f64,
    speed: f64,
    mobility: f64,
    /// Share of its speed it spends on closing the distance of this pair.
    eager: f64,
}

/// How busy each fighter is, by the enemy its attacks reach.
type Busy = [[f64; MAX_SIDE]; MAX_UNITS];

/// Everyone walks from where they stood in the middle of one step to the middle of the next, so
/// that reach is judged there.
#[derive(Default)]
pub(crate) struct Walk {
    /// Second half of the last step, still to be walked.
    owed: f64,
    /// What the last look showed, and how long after the one before it, if there was one.
    busy: Busy,
    since: f64,
    /// The attention of each fighter as of the last look at which every enemy was within reach.
    split: Busy,
    /// For how long each one is out of reach in the second half of the last step.
    gone: [f64; MAX_UNITS],
}

impl Walk {
    /// `aim` is the latest picture of who is within whose reach.
    pub fn advance(
        &mut self,
        roster: &Roster,
        board: &mut Board,
        views: &[View; MAX_UNITS],
        aim: &[Aim; MAX_UNITS],
        dt: f64,
    ) {
        let seconds = self.owed + 0.5 * dt;
        let mut busy = self.busy(roster, views, aim, seconds);
        for (j, view) in views.iter().enumerate().take(roster.units.len()) {
            let away = self.away(j, &mut board.state[j], view, dt);
            if away > 0.0 {
                self.leave(roster, (j, (away / seconds).at_most(1.0)), &mut busy);
            }
        }
        self.owed = 0.5 * dt;
        let mut walkers = [Walker::default(); MAX_UNITS];
        let mut all = [0.0; MAX_UNITS];
        for (i, unit) in roster.units.iter().enumerate() {
            all[i] = busy[i].iter().sum();
            walkers[i] = Walker {
                stance: unit.stance + views[i].range,
                speed: views[i].speed,
                mobility: views[i].mobility,
                eager: 1.0,
            };
        }
        // Walking to someone else is slower for whoever is busy.
        let walker = |i: usize, towards: usize| Walker {
            eager: 1.0 - HOLD * (all[i] - busy[i][towards]).at_least(0.0).at_most(1.0),
            ..walkers[i]
        };
        let next = 0.5 * dt / seconds;
        for (a, i) in roster.team(0).enumerate() {
            for (b, j) in roster.team(1).enumerate() {
                let (one, two) = (walker(i, b), walker(j, a));
                let (long, short) = if one.stance >= two.stance {
                    (one, two)
                } else {
                    (two, one)
                };
                let kiting = ramp(long.stance - short.stance, 0.0, OUTRANGE_BAND);
                let room = ramp(LEASH - board.retreated[a][b], 0.0, 200.0);
                let retreat = roster.tuning.kite_speed * long.speed * kiting * room;
                let was = board.distance[a][b];
                let (now, fought) = step_by_step(was, seconds, retreat, (long, short));
                board.retreated[a][b] += retreat * fought;
                board.distance[a][b] = now;
                board.drift[a][b] = (now - was).abs() * next;
            }
        }
    }

    /// For how many seconds of the walk up to the middle of this step someone is out of reach, where
    /// nobody can be busy with it.
    fn away(&mut self, j: usize, state: &mut State, view: &View, dt: f64) -> f64 {
        let (gone, half) = ((1.0 - view.caught) * dt, 0.5 * dt);
        let before = std::mem::replace(&mut self.gone[j], (gone - half).at_least(0.0));
        before + std::mem::take(&mut state.missed) + gone.at_most(half)
    }

    /// For `away` of the walk nobody is busy with `j`, and those who were turn to the others.
    fn leave(&self, roster: &Roster, (j, away): (usize, f64), busy: &mut Busy) {
        let place = roster.local(j);
        for i in roster.foes(j) {
            let own = self.split[i][place];
            let others = 1.0 + away * own / (1.0 - own).at_least(f64::MIN_POSITIVE);
            for (k, busy) in busy[i].iter_mut().enumerate() {
                *busy *= if k == place { 1.0 - away } else { others };
            }
        }
    }

    /// How busy everyone is halfway through the next `seconds`. The last look is as old as the walk
    /// is long, so whoever was coming into reach by then has come closer since.
    fn busy(
        &mut self,
        roster: &Roster,
        views: &[View; MAX_UNITS],
        aim: &[Aim; MAX_UNITS],
        seconds: f64,
    ) -> Busy {
        let ahead = if self.since > 0.0 {
            0.5 * seconds / self.since
        } else {
            0.0
        };
        let mut busy = Busy::default();
        for (i, (busy, unit)) in busy.iter_mut().zip(&roster.units).enumerate() {
            let (aim, range) = (&aim[i], unit.stats.attack_range + views[i].range);
            if aim.whole {
                self.split[i] = aim.share;
                *busy = aim.within(range);
            } else {
                // Someone out of reach then draws as much as it did once it is back.
                for (k, busy) in busy.iter_mut().enumerate().take(aim.count) {
                    *busy = self.split[i][k] * aim.reach(k, range);
                }
            }
            let before = std::mem::replace(&mut self.busy[i], *busy);
            for (now, before) in busy.iter_mut().zip(before) {
                let then = *now + ahead * (*now - before);
                *now = then.at_least(0.0).at_most(1.0);
            }
        }
        // The first time there was nobody to look at yet.
        self.since = if self.owed > 0.0 { seconds } else { 0.0 };
        busy
    }
}

/// Where a pair at `distance` is after `seconds`, and for how many of them it was within reach of
/// the `long` side, which then backs off at `retreat`.
fn step_by_step(
    mut distance: f64,
    seconds: f64,
    retreat: f64,
    (long, short): (Walker, Walker),
) -> (f64, f64) {
    let mut left = seconds;
    if distance > long.stance {
        // Nobody rushes in ahead of its team: until the first blows everyone comes at a walking
        // pace, or being faster would mean taking them all alone.
        let closing = WALK * (long.mobility * long.eager + short.mobility * short.eager);
        let needed = (distance - long.stance) / closing.at_least(1.0e-9);
        distance -= closing * left.at_most(needed);
        left = (left - needed).at_least(0.0);
    }
    if left > 0.0 {
        let chase = short.speed * short.eager;
        distance = within(distance, left, retreat, chase, long.stance, short.stance);
    }
    (distance, left)
}

/// The distance after `time` once the long side is in range: it backs off at `retreat` while the
/// short side follows at `chase` until it is at `short`; the long side never leaves `long`.
fn within(distance: f64, time: f64, retreat: f64, chase: f64, long: f64, short: f64) -> f64 {
    let mut distance = distance;
    let mut time = time;
    if distance < short && retreat > 0.0 {
        // The short side does not move while it already reaches.
        let needed = (short - distance) / retreat;
        distance += retreat * time.at_most(needed);
        time = (time - needed).at_least(0.0);
    }
    let net = retreat - chase;
    if net > 0.0 {
        (distance + net * time).at_most(long)
    } else if distance > short {
        (distance + net * time).at_least(short)
    } else {
        distance
    }
}
