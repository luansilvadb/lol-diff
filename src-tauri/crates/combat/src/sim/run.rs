//! The loop: picture, everyone acts, everything lands, measure, until one team is down or the
//! fight is over anyway.

use super::act::act;
use super::aim::Aim;
use super::aims::aims;
use super::board::{Board, Opening};
use super::clock::Clock;
use super::coef::{coefs, Coef};
use super::constants::{MAX_SIDE, MAX_UNITS};
use super::dash::dashes;
use super::escape::Leaving;
use super::events::Events;
use super::focus::pulls;
use super::grid::steps;
use super::haunt;
use super::inbox::Inbox;
use super::ledger::Ledger;
use super::measure::{Measure, Seen};
use super::motion::Walk;
use super::roster::Roster;
use super::settle::{leech, settle};
use super::shared::hand_out;
use super::sides::{cut_at_death, health, lives, totals, under_fire};
use super::smooth::ramp;
use super::standing::standing;
use super::step::Step;
use super::tally::Tally;
use super::view::{look, View};
use super::{apart, at_line, contact, guard, sides, statuses, waits};

/// Share of the fights below which what still happens in them is left out.
const NEGLIGIBLE: f64 = 1.0e-4;

pub(crate) fn run<L: Ledger>(
    roster: &Roster,
    opening: &Opening,
    scale: f64,
    ledger: &mut L,
) -> Measure {
    let mut board = Board::new(roster, opening);
    let (mut grants, mut waiting) = (Vec::with_capacity(32), Vec::new());
    // Who is within reach, as of the latest step: nobody yet.
    let mut aim = [Aim::default(); MAX_UNITS];
    // Written over in each step: clearing them all would cost a duel more than its fighting does.
    let mut view = [View::default(); MAX_UNITS];
    let mut coef = [Coef::default(); MAX_UNITS];
    let mut inbox = [Inbox::default(); MAX_UNITS];
    let mut events = Events::default();
    let mut end = health(roster, &board);
    let mut measure = Measure::new(standing(roster, &board, &end), totals(roster, &end));
    let mut clock = Clock::new(opening.half);
    let mut leaving = Leaving::default();
    let pulls = pulls(roster);
    let mut walk = Walk::default();
    for (from, dt) in steps(scale) {
        let before = end;
        let lives = lives(&board);
        let alive = totals(roster, &before);
        let haunted = haunt::haunted(roster, &board.haunt);
        if over(alive, haunted) || clock.over() {
            break;
        }
        let ready = opening.delay.map(|delay| ramp(from + dt - delay, 0.0, dt));
        let time = from + 0.5 * dt;
        board.lend(roster, dt);
        look(roster, &board, from, dt, ready, &mut view);
        hold_bonus_health(roster, &mut board, &view);
        walk.advance(roster, &mut board, &view, &aim, dt);
        aims(roster, &board, &view, &pulls, &mut aim);
        apart::seclude(roster, &board, &view, &mut aim, dt);
        coefs(roster, &board, &view, &aim, dt, &mut coef);
        inbox[..roster.units.len()].fill(Inbox::default());
        let under_fire = under_fire(roster, &view, &aim);
        let mut cover = [0.0; MAX_UNITS];
        for (i, cover) in cover.iter_mut().enumerate().take(roster.units.len()) {
            *cover = waits::cover(roster, &board, i, dt);
        }
        let helped = |side| roster.team(side).map(|i| view[i].helped).sum();
        let mut step = Step {
            roster,
            board: &mut board,
            view: &view,
            aim: &aim,
            coef: &coef,
            cover,
            helped: [0, 1].map(helped),
            inbox: &mut inbox,
            grants: &mut grants,
            waiting: &mut waiting,
            control: [0.0; MAX_UNITS],
            impaired: [0.0; MAX_UNITS],
            immobilized: [0.0; MAX_UNITS],
            supported: [0.0; MAX_UNITS],
            swings: [0.0; MAX_UNITS],
            keys: [0.0; MAX_UNITS],
            abilities: Default::default(),
            landed: Default::default(),
            dash: [[0.0; MAX_SIDE]; MAX_UNITS],
            undying: std::array::from_fn(|i| view[i].undying),
            shrugged: [0.0; MAX_UNITS],
            heading: None,
            under_fire,
            ledger: &mut *ledger,
            dt,
            time,
        };
        for i in 0..roster.units.len() {
            act(&mut step, i, &mut events);
        }
        hand_out(&mut step);
        let mut tally = Tally::default();
        guard::spare(&mut step, &mut tally);
        at_line::run(&mut step, &mut events);
        leech(&step, &mut tally);
        let excess = [0, 1].map(|side| settle(&mut step, side, &mut tally));
        statuses::granted(&mut step);
        let (control, lengths) = (step.control, step.dash);
        let took = totals(
            roster,
            &std::array::from_fn(|i| before[i] + step.shrugged[i]),
        );
        if roster.shares_hits {
            step.board.landed = step.landed;
        }
        let acted = [step.swings, step.keys];
        let touch = step.under_fire[0].max(step.under_fire[1]);
        dashes(roster, &mut board, &view, &lengths);
        let begun = contact::engage(roster, &mut board, &tally, dt);

        end = health(roster, &board);
        let left = sides::lives(&board);
        let revived: [bool; MAX_UNITS] = std::array::from_fn(|i| left[i] < lives[i]);
        let now = standing(roster, &board, &end);
        let fell = (&took, &excess, &revived);
        let (share, parts) = cut_at_death(roster, &before, &mut end, fell, haunted);
        let lost = [0, 1].map(|side| measure.down(roster, side));
        let touching = touch * dt * share;
        let still = leaving.pass(roster, &board, (&view, &aim), lost, (dt, touching));
        let seen = Seen {
            tally: &tally,
            control: &control,
            acted: &acted,
            begun: &begun,
            seconds: dt * share,
            share,
            whole: dt,
            parts,
            so_far: clock.pass(touching),
            still,
            clock: &clock,
        };
        let left = totals(roster, &end);
        let (fallen, chance) = measure.add(roster, &seen, &now, left);
        (board.fallen, board.haunt) = (fallen, measure.haunt);
        ledger.commit(roster.split, chance.map(|c| c * share), &tally.dealt);
        // Nothing that comes after what hardly any fight gets to can be told from nothing.
        let matters = chance.into_iter().fold(0.0, f64::max) > NEGLIGIBLE;
        if over(left, haunt::haunted(roster, &board.haunt)) || !matters {
            break;
        }
    }
    measure
}

/// A side with no health left and nobody still acting past its death is gone.
fn over(left: [f64; 2], haunted: [bool; 2]) -> bool {
    (left[0] <= 0.0 && !haunted[0]) || (left[1] <= 0.0 && !haunted[1])
}

/// Bonus health gained during the fight comes with the health to fill it, and takes only what
/// no longer fits when it goes.
fn hold_bonus_health(roster: &Roster, board: &mut Board, view: &[View; MAX_UNITS]) {
    for (i, state) in board.state.iter_mut().enumerate().take(roster.units.len()) {
        // Whatever it takes away, there is a point of it left to stand on.
        let now = view[i].bonus.health.max(1.0 - roster.units[i].stats.health);
        if now == state.extra || state.health <= 0.0 {
            continue;
        }
        state.health += (now - state.extra).max(0.0) * state.up;
        state.extra = now;
        state.health = state
            .health
            .min((roster.units[i].stats.health + now) * state.up);
    }
}
