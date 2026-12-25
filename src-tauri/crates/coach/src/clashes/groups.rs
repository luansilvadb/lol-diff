//! The guesses side by side, over all the fights and over each kind of them.

use serde::Serialize;

use super::bout::Bout;
use super::models::{Judged, Model};
use super::score::{loss, mean, right, Score};
use crate::facts::Tier;

pub(super) const SIZES: [&str; 5] = ["1 x 1", "2 x 2", "3 x 3", "4 x 4 or more", "uneven"];

/// The place of a fight in `SIZES`.
pub(super) fn size(bout: &Bout) -> usize {
    match [bout.people[0].len(), bout.people[1].len()] {
        [one, two] if one != two => 4,
        [one, _] => one.clamp(1, 4) - 1,
    }
}

const MINUTES: [&str; 3] = ["before 14", "14 to 25", "25 and later"];

fn minute(bout: &Bout) -> usize {
    usize::from(bout.minute >= 14.0) + usize::from(bout.minute >= 25.0)
}

/// A rank nobody told counts with the middle.
fn tier(bout: &Bout) -> usize {
    let tier = Tier::of(&bout.tier).unwrap_or(Tier::Middle);
    Tier::ALL
        .iter()
        .position(|&one| one == tier)
        .unwrap_or_default()
}

/// A kind of fight, and how each guess did there.
#[derive(Clone, Debug, Serialize)]
pub struct Group {
    pub name: String,
    pub fights: usize,
    /// Share of fights guessed right: more gold, simulator, gold with levels and numbers, both.
    pub right: [Score; 4],
    /// Mean surprise of the last three.
    pub loss: [Score; 3],
    /// People lost by the side that lost most and by the other, simulated and real. The simulator
    /// is asked who that is: its own loser, not the real one.
    pub falls: [f64; 2],
    pub fell: [f64; 2],
    /// What the margin takes off the surprise of whoever knows gold, levels and numbers.
    pub gain: Score,
    /// What it adds to how often that is right.
    pub more_right: Score,
}

fn group(name: &str, all: &[(&Bout, &Judged)]) -> Group {
    let over = |of: &dyn Fn(&Bout, &Judged) -> f64| {
        mean(all.iter().map(|(bout, said)| (bout.game, of(bout, said))))
    };
    let right_of = |model: Model| over(&|b, said| right(said.of(model), b.won()));
    let loss_of = |model: Model| over(&|b, said| loss(said.of(model), b.won()));
    let lost = |of: &dyn Fn(&Bout) -> [f64; 2]| {
        let most = over(&|b, _| of(b)[0].max(of(b)[1])).mean;
        [most, over(&|b, _| of(b)[0].min(of(b)[1])).mean]
    };
    let (known, both) = (Model::Known, Model::Both);
    Group {
        name: name.to_string(),
        fights: all.len(),
        right: [Model::Gold, Model::Simulator, known, both].map(right_of),
        loss: [Model::Simulator, known, both].map(loss_of),
        falls: lost(&|b| b.falls),
        fell: lost(&|b| b.fell),
        gain: over(&|b, said| loss(said.of(known), b.won()) - loss(said.of(both), b.won())),
        more_right: over(&|b, said| right(said.of(both), b.won()) - right(said.of(known), b.won())),
    }
}

/// How much less surprised whoever knows gold, levels, numbers and the simulator is by the same
/// fights when the simulator says the second instead of the first.
pub fn apart(one: (&[Bout], &[Judged]), other: (&[Bout], &[Judged])) -> Score {
    let losses = |(bouts, said): (&[Bout], &[Judged])| -> Vec<f64> {
        let all = bouts.iter().zip(said);
        all.map(|(bout, said)| loss(said.both, bout.won()))
            .collect()
    };
    let (before, after) = (losses(one), losses(other));
    let less = one.0.iter().zip(before.iter().zip(after));
    mean(less.map(|(bout, (before, after))| (bout.game, before - after)))
}

/// All the fights, those with as many on both sides, and each size, stretch of the match and rank.
pub fn groups(bouts: &[Bout], said: &[Judged]) -> Vec<Group> {
    let all: Vec<(&Bout, &Judged)> = bouts.iter().zip(said).collect();
    let of = |name: &str, belongs: &dyn Fn(&Bout) -> bool| {
        let some: Vec<_> = all.iter().copied().filter(|(b, _)| belongs(b)).collect();
        group(name, &some)
    };
    let mut out = vec![of("all", &|_| true), of("even", &|b| size(b) < 4)];
    let mut each = |names: &[&str], kind: &dyn Fn(&Bout) -> usize| {
        let names = names.iter().enumerate();
        out.extend(names.map(|(at, name)| of(name, &|b| kind(b) == at)));
    };
    each(&SIZES, &size);
    each(&MINUTES, &minute);
    each(&Tier::ALL.map(Tier::name), &tier);
    out.retain(|group| group.fights > 0);
    out
}
