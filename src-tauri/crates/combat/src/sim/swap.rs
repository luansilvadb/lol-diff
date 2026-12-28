//! Two attacks held in turns. On each enemy the one in hand is the one that serves there: the
//! farther one for whom the first does not reach or who has company, the first one for the rest,
//! and each as often as an ordinary player has it in hand by then.

use super::blow::Blow;
use super::casting::enough;
use super::constants::MAX_SIDE;
use super::ledger::Ledger;
use super::smooth::Bounds;
use super::step::Step;
use crate::input::BoostStat;
use crate::model::compile_swap::Second;
use crate::outcome::Source;
use crate::rules::pace;

/// The attacks of a step by enemy: all of them, those made with the second one, and what that one
/// lands on whoever stands beside its targets.
pub(crate) struct Hands {
    pub swings: [f64; MAX_SIDE],
    pub second: [f64; MAX_SIDE],
    pub beside: [f64; MAX_SIDE],
}

impl Hands {
    /// With one attack only.
    pub fn first(swings: [f64; MAX_SIDE]) -> Self {
        Self {
            swings,
            second: [0.0; MAX_SIDE],
            beside: [0.0; MAX_SIDE],
        }
    }
}

/// Where the time of the step goes: with each attack on each enemy, at its own range.
#[derive(Default)]
struct Time {
    first: [f64; MAX_SIDE],
    second: [f64; MAX_SIDE],
    /// Of each enemy, the share of the time on it that the second is in hand.
    in_hand: [f64; MAX_SIDE],
    beside: [f64; MAX_SIDE],
}

/// `swings` of the first attack fit the step, `range` is its own, and `fit` tells how many fit at
/// any other rate. Takes the mana of the second one, which goes on only as long as there is some.
pub(crate) fn hands<L: Ledger>(
    step: &mut Step<L>,
    i: usize,
    second: &Second,
    (range, swings): (f64, f64),
    fit: impl Fn(f64) -> f64,
) -> Hands {
    let quick = fit(rate(step, i, second)).at_least(0.0);
    let time = time(step, i, second, range);
    let wanted = second.mana * quick * time.second.iter().sum::<f64>();
    let mana = &mut step.board.state[i].mana;
    let paid = enough(wanted, *mana);
    *mana = (*mana - wanted * paid).at_least(0.0);
    let mut out = Hands::first([0.0; MAX_SIDE]);
    for k in 0..MAX_SIDE {
        out.second[k] = time.second[k] * paid * quick;
        out.swings[k] = time.first[k] * (1.0 - time.in_hand[k] * paid) * swings + out.second[k];
        out.beside[k] = time.beside[k] * paid * quick;
    }
    out
}

/// What the second attack deals, to whom it is aimed at and to those beside, who get none of what
/// comes with a hit.
pub(crate) fn strike<L: Ledger>(
    step: &mut Step<L>,
    i: usize,
    second: &Second,
    hands: &Hands,
    kept: &[f64; MAX_SIDE],
) {
    let on: [f64; MAX_SIDE] = std::array::from_fn(|k| hands.second[k] * kept[k]);
    step.volley(i, &second.hits, &on, Blow::ATTACK, Source::Attack);
    let by = Source::Effect(usize::from(second.source));
    step.volley(i, &second.hits, &hands.beside, Blow::STAYS, by);
}

fn time<L: Ledger>(step: &Step<L>, i: usize, second: &Second, range: f64) -> Time {
    let aim = &step.aim[i];
    let further = range + second.further;
    let (near, far) = (aim.spread(range), aim.spread(further));
    let standing: [f64; MAX_SIDE] = std::array::from_fn(|k| {
        let there = aim.present(k) * aim.caught[k];
        if k < aim.count {
            there
        } else {
            0.0
        }
    });
    let mut time = Time {
        first: near,
        ..Time::default()
    };
    for k in 0..aim.count {
        let (short, long) = (aim.reach(k, range), aim.reach(k, further));
        if long <= 0.0 {
            continue;
        }
        let others = standing.iter().sum::<f64>() - standing[k];
        // How many it would get beside this one, and how likely it is that there is anyone.
        let gets = step.roster.crowd * second.beside.at_most(others.at_least(0.0));
        let company = gets.at_most(1.0);
        let better = short * company + (long - short);
        let worse = short * (1.0 - company);
        time.in_hand[k] = (second.right * better + (1.0 - second.right) * worse) / long;
        time.second[k] = far[k] * time.in_hand[k];
        if others <= 0.0 {
            continue;
        }
        // Taken up for the company, it finds it there: only the time it was taken up for that,
        // or for the range, counts.
        let landed = far[k] * second.right * gets / others;
        for (j, beside) in time.beside.iter_mut().enumerate() {
            if j != k {
                *beside += landed * standing[j];
            }
        }
    }
    time
}

/// Attacks per second with the second one: without what the first one's stacks give, and with less
/// of the rest of the bonus.
fn rate<L: Ledger>(step: &Step<L>, i: usize, second: &Second) -> f64 {
    let unit = &step.roster.units[i];
    let own = second.own.map_or(0.0, |at| {
        let each = unit.offense.stacks[at].each.iter();
        let speed = each.filter(|(stat, _)| *stat == BoostStat::AttackSpeed);
        speed.map(|(_, each)| each).sum::<f64>() * step.board.memory[i].stacks[at].0
    });
    let gained = (step.view[i].bonus.attack_speed - own) * (1.0 - second.slower);
    pace::attack_speed(
        unit.stats.attack_speed,
        unit.stats.attack_speed_ratio,
        gained - second.lost,
    )
}
