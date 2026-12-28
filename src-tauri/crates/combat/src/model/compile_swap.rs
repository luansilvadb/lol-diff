//! A second attack held in turns with the first, and the stacks the first one alone builds.

use super::lower::Against;
use super::offense::{Offense, Stack};
use super::payload::Hit;
use super::sanitize::{number, positive, share};
use super::sanitize_words::bonus;
use crate::input::SecondAttack;

/// `input::SecondAttack`, lowered.
#[derive(Clone, Debug)]
pub(crate) struct Second {
    pub source: u8,
    pub further: f64,
    pub hits: Vec<Hit>,
    pub beside: f64,
    pub slower: f64,
    pub lost: f64,
    pub mana: f64,
    pub right: f64,
    /// Where the stacks of the first one are among `Offense::stacks`.
    pub own: Option<usize>,
}

pub(crate) fn lower(second: &SecondAttack, source: u8, ctx: &Against, offense: &mut Offense) {
    let first = &second.first;
    let own = (first.max > 0.0).then(|| {
        offense.stacks.push(Stack {
            source,
            per_attack: positive(first.per_attack),
            max: positive(first.max),
            seconds: ctx.felt(positive(first.seconds)),
            each: bonus(&first.each),
            of_first: true,
            ..Stack::default()
        });
        offense.stacks.len() - 1
    });
    offense.second = Some(Second {
        source,
        further: number(second.further, 0.0, 2000.0),
        hits: ctx.hits(&second.hits),
        beside: number(second.beside, 0.0, 5.0),
        slower: share(second.slower),
        lost: number(second.lost, 0.0, 10.0),
        mana: positive(second.mana),
        right: share(second.right),
        own,
    });
}
