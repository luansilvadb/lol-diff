//! What else is searched for beside the path that was told: the rest of it where something no
//! longer goes, and another path to tell with it.

use crate::search::{differs, finish, late, search, Context, Found, Shape};
use crate::stage::Situation;
use crate::value::memo::Evaluator;

/// The path to hold against a new one, and whether there is anything in it to hold. `agreed` is
/// `fitting` without what no longer goes: what comes before the first such hole stays, and only the
/// rest is searched again. With the hole at the very start a search fills it.
pub(super) fn repaired(
    ctx: &Context,
    eval: &mut Evaluator,
    shape: &Shape,
    situation: &Situation,
    fitting: &[u32],
    agreed: Vec<u32>,
) -> (Vec<u32>, bool) {
    let whole = agreed.len() == fitting.len();
    // A pair swapped for another is no hole: what comes after it still stands.
    let boots = |id: u32| ctx.catalog.is_boots(id);
    let same = agreed
        .iter()
        .zip(fitting)
        .take_while(|&(&a, &b)| a == b || boots(a) && boots(b));
    let held: Vec<u32> = same.map(|(&id, _)| id).collect();
    if whole || held.is_empty() {
        let holds = whole && !agreed.is_empty();
        return (agreed, holds);
    }
    let from_there = shape.clone().led_by(held);
    // Nothing is preferred: the path with the hole is shorter, and would win by tying.
    let mut found = search(ctx, eval, &from_there, situation, None);
    // What is found here is held from now on: the most used of a tie is chosen now or never.
    finish(ctx, eval, &from_there, situation, &mut found, !ctx.rough);
    let holds = !found.order.is_empty();
    (found.order, holds)
}

/// The boots of `before` that `after` has others in the place of. What else differs says that more
/// than the boots changed, and none is told.
pub(super) fn swapped(ctx: &Context, before: &[u32], after: &[u32]) -> Option<(u32, u32)> {
    let boots = |id: u32| ctx.catalog.is_boots(id);
    let mut changed = before.iter().zip(after).filter(|(a, b)| a != b);
    let (&old, &new) = changed.next()?;
    let alone = changed.next().is_none() && before.len() == after.len();
    (alone && boots(old) && boots(new)).then_some((old, new))
}

/// The first of `others` that is another path than `kept`, with its last places filled like those
/// of any path; none when no one is.
pub(super) fn second(
    ctx: &Context,
    eval: &mut Evaluator,
    shape: &Shape,
    situation: &Situation,
    kept: &[u32],
    others: [Option<(Vec<u32>, f64)>; 2],
) -> Option<(Vec<u32>, f64)> {
    let mut others = others.into_iter().flatten();
    others.find_map(|(order, value)| {
        if !differs(ctx, &order, kept) {
            return None;
        }
        let mut path = Found {
            order,
            value,
            idle: 0.0,
            runner_up: None,
            close: Vec::new(),
            rival: None,
        };
        // A sketch never gets to the last places.
        if !ctx.rough {
            late(ctx, eval, shape, situation, &mut path);
        }
        differs(ctx, &path.order, kept).then_some((path.order, path.value))
    })
}
