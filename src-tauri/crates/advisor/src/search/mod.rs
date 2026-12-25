//! The best order of the targets still to be completed: cut the candidates, grow paths, value the
//! finalists in full and choose.

mod beam;
mod complete;
mod context;
mod moves;
mod pick;
mod prune;
mod refine;
mod screen;
mod shape;
mod starts;
mod steady;
mod timing;

pub(crate) use context::Context;
pub(crate) use shape::Shape;

use crate::stage::Situation;
use crate::value::memo::Evaluator;

pub(crate) struct Found {
    pub order: Vec<u32>,
    pub value: f64,
    /// The value of buying nothing more.
    pub idle: f64,
    pub runner_up: Option<(Vec<u32>, f64)>,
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
    };
    if shape.length() == 0 {
        return nothing;
    }
    let pool = prune::prune(ctx, eval, shape, situation);
    let nodes = beam::beam(ctx, eval, shape, &pool);
    let valued = refine::refine(ctx, eval, shape, &pool, nodes, preferred);
    let first = steady::steadiest(ctx, eval, shape, (&valued, idle), preferred);
    match pick::pick(ctx.catalog, shape, (&valued, first), idle, preferred) {
        (Some((order, value)), runner_up) => Found {
            order,
            value,
            idle,
            runner_up,
        },
        (None, _) => nothing,
    }
}
