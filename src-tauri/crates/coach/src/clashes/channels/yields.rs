//! How much of a point of the simulator there is in real life, for each channel.

use serde::Serialize;

use super::parted::{Parted, CHANNELS};
use super::Channel;
use crate::clashes::bout::Bout;
use crate::clashes::groups::{size, SIZES};
use crate::clashes::models::figures;
use crate::clashes::score::Score;
use crate::clashes::weigh::{together, weigh};

/// Two channels whose parts go together this closely cannot be told apart by who won.
const JOINED: f64 = 0.7;
/// Deaths a channel has to move a fight by, typically, before anything is said of it.
const LEAST: f64 = 0.002;
/// Fewer fights than this say nothing of so many figures.
const FEWEST: usize = 200;

/// What a channel gives in fights of some size: how much the odds move, in logits, for each death
/// it is said to be worth. As much as `Yields::whole` if the simulator is as right about it as about
/// the rest; 0 if nothing of it shows in who wins.
#[derive(Clone, Debug, Serialize)]
pub struct Yield {
    pub name: String,
    /// Deaths a pair it typically moves a fight by.
    pub moves: f64,
    /// How its part goes with what the simulator says without it: near 1 or -1 they cannot be told
    /// apart, and what it gives is not to be believed.
    pub with_rest: f64,
    /// Beside the rest of the margin, and beside every other channel on its own.
    pub gives: Score,
    pub beside_all: Score,
}

/// What every channel gives in fights of some size.
#[derive(Clone, Debug, Serialize)]
pub struct Yields {
    pub name: String,
    pub fights: usize,
    pub whole: Score,
    /// What is left with every channel taken away: damage to one, and lasting under it.
    pub core: Score,
    pub channels: Vec<Yield>,
}

/// Channels told as one, and what they come to in each fight.
type Column = (Vec<Channel>, Vec<f64>);

/// The channels that move these fights at all, with those that always go together told as one.
fn columns(all: &[&Parted]) -> Vec<Column> {
    let every = Channel::ALL.iter().enumerate();
    let mut out: Vec<Column> = every
        .map(|(at, &channel)| (vec![channel], all.iter().map(|one| one.parts[at]).collect()))
        .collect();
    out.retain(|(_, parts)| typical(parts) > LEAST);
    loop {
        let pairs = (0..out.len()).flat_map(|a| (0..a).map(move |b| (b, a)));
        let closest = pairs
            .map(|(a, b)| (together(&out[a].1, &out[b].1).abs(), a, b))
            .max_by(|one, other| one.0.total_cmp(&other.0));
        let Some((_, a, b)) = closest.filter(|pair| pair.0 > JOINED) else {
            return out;
        };
        let (channels, parts) = out.remove(b);
        out[a].0.extend(channels);
        let sums = out[a].1.iter_mut().zip(parts);
        sums.for_each(|(sum, part)| *sum += part);
    }
}

fn typical(parts: &[f64]) -> f64 {
    let squares: f64 = parts.iter().map(|part| part * part).sum();
    (squares / parts.len().max(1) as f64).sqrt()
}

fn of(name: &str, all: &[&Parted]) -> Yields {
    let row = |one: &Parted| (one.bout.game, figures(&one.bout), one.bout.won());
    let whole = weigh(all.iter().map(|one| {
        let (game, [a, b, c, d], won) = row(one);
        (game, [a, b, c, d, one.whole], won)
    }));
    let columns = columns(all);
    // Everything beside everything: gold and the like, the core, and as many channels as are left.
    let beside = weigh(all.iter().enumerate().map(|(at, one)| {
        let (game, known, won) = row(one);
        let mut figures = [0.0; 5 + CHANNELS];
        figures[..4].copy_from_slice(&known);
        figures[4] = one.core;
        for (figure, (_, parts)) in figures[5..].iter_mut().zip(&columns) {
            *figure = parts[at];
        }
        (game, figures, won)
    }));
    let told = columns.iter().enumerate().map(|(at, (channels, parts))| {
        let rest: Vec<f64> = all.iter().zip(parts).map(|(o, p)| o.whole - p).collect();
        let alone = weigh(all.iter().enumerate().map(|(at, one)| {
            let (game, [a, b, c, d], won) = row(one);
            (game, [a, b, c, d, rest[at], parts[at]], won)
        }));
        let names: Vec<&str> = channels.iter().map(|channel| channel.name()).collect();
        Yield {
            name: names.join(" + "),
            moves: typical(parts),
            with_rest: together(parts, &rest),
            gives: alone[5],
            beside_all: beside[5 + at],
        }
    });
    Yields {
        name: name.to_string(),
        fights: all.len(),
        whole: whole[4],
        core: beside[4],
        channels: told.collect(),
    }
}

/// What each channel gives, by size of fight. Fights of three or more are also told together,
/// uneven ones too: apart, each has too few to say much.
pub fn yields(all: &[Parted]) -> Vec<Yields> {
    let told = |name: &str, is: &dyn Fn(&Bout) -> bool| {
        let some: Vec<&Parted> = all.iter().filter(|one| is(&one.bout)).collect();
        (some.len() >= FEWEST).then(|| of(name, &some))
    };
    let sizes = SIZES.iter().take(4).enumerate();
    let mut out: Vec<Option<Yields>> = sizes
        .map(|(at, name)| told(name, &|bout| size(bout) == at))
        .collect();
    let many = |bout: &Bout| bout.people.iter().all(|side| side.len() >= 3);
    out.push(told("three or more a side", &many));
    out.into_iter().flatten().collect()
}
