//! The best order of the targets still to be completed: cut the candidates, grow paths, value the
//! finalists in full and choose.

mod apart;
mod beam;
mod complete;
mod context;
mod doubt;
mod late;
mod moves;
mod pick;
mod places;
mod prune;
mod refine;
mod screen;
mod settle;
mod shape;
mod starts;
mod steady;
mod timing;
mod used;

pub use apart::Apart;
pub(crate) use context::Context;
pub(crate) use late::{alternatives, completed, differs, late, FAR};
pub use places::Places;
pub(crate) use shape::Shape;
pub(crate) use used::finish;

use crate::stage::Situation;
use crate::value::memo::Evaluator;

pub(crate) struct Found {
    pub order: Vec<u32>,
    pub value: f64,
    /// The value of buying nothing more.
    pub idle: f64,
    pub runner_up: Option<(Vec<u32>, f64)>,
    /// The paths as good as `order`, best first: what there is to tell of them is only known once
    /// the answer stands.
    pub close: Vec<Vec<u32>>,
    /// The most used path as good as `order`, where it is another one. Which of the two is told is
    /// only known once both are finished (`finish`).
    pub rival: Option<pick::Told>,
}

/// The value of keeping the inventory as it is.
pub(crate) fn idle(ctx: &Context, eval: &mut Evaluator) -> f64 {
    ctx.exact(eval, &[Vec::new()])
        .first()
        .copied()
        .unwrap_or(0.0)
}

pub(crate) fn search(
    ctx: &Context,
    eval: &mut Evaluator,
    shape: &Shape,
    situation: &Situation,
    preferred: Option<&[u32]>,
) -> Found {
    let idle = idle(ctx, eval);
    let nothing = Found {
        order: Vec::new(),
        value: idle,
        idle,
        runner_up: None,
        close: Vec::new(),
        rival: None,
    };
    if shape.length() == 0 {
        return nothing;
    }
    // What to go for is chosen in the match as it usually is by now, whatever gold I have: with a
    // little more or less the search would look at other paths, and turn a tie over for no reason.
    let usual = steady::usual(ctx);
    let level = (usual != 1.0).then(|| ctx.with_gold(usual));
    let mut calm = eval.usual();
    let mine = level.is_none() && calm.is_none();
    let (found, pool) = {
        let ctx = level.as_ref().unwrap_or(ctx);
        let eval = calm.as_mut().unwrap_or(eval);
        let idle = if mine { idle } else { self::idle(ctx, eval) };
        let pool = prune::prune(ctx, eval, shape, situation);
        let nodes = beam::beam(ctx, eval, shape, &pool);
        let valued = refine::refine(ctx, eval, shape, &pool, nodes, preferred);
        let first = steady::steadiest(ctx, eval, shape, (&valued, idle), preferred);
        ((valued, first), pool)
    };
    eval.count(calm.map_or(0, |calm| calm.calls()));
    let (valued, first) = if mine {
        found
    } else {
        settle::settle(ctx, eval, (shape, &pool), found, idle)
    };
    match pick::pick(ctx, shape, (&valued, first), idle, preferred) {
        (Some((chosen, runner_up)), rival) => {
            let chosen = starts::sooner_boots(ctx, eval, shape, chosen);
            let rival =
                rival.map(|(path, second)| (starts::sooner_boots(ctx, eval, shape, path), second));
            let rival = rival.filter(|(path, _)| path.0 != chosen.0);
            let close = pick::tied(ctx, shape, &valued, &chosen, idle);
            let close = close.into_iter().map(|tied| tied.0.clone()).collect();
            Found {
                order: chosen.0,
                value: chosen.1,
                idle,
                runner_up,
                close,
                rival,
            }
        }
        (None, _) => nothing,
    }
}
