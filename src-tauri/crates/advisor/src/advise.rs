//! The one call the app makes: the path, what to buy now and what to remember for next time.

use crate::hold::{self, Decision};
use crate::next::shop;
use crate::request::{Advice, Previous, Request};
use crate::search::{search, Context, Shape};
use crate::timeline::Opening;
use crate::value::memo::Evaluator;
use crate::{Catalog, Config, Judge};

/// The same request and the same judge always give the same advice, on any number of threads.
pub fn advise(catalog: &Catalog, judge: &dyn Judge, request: &Request, config: &Config) -> Advice {
    planned(Context::new(catalog, request, config), judge, request)
}

/// `advise` for whoever only has to know about what will be held when: nothing is asked to tell
/// apart first items that are as good as each other.
pub fn sketch(catalog: &Catalog, judge: &dyn Judge, request: &Request, config: &Config) -> Advice {
    let mut ctx = Context::new(catalog, request, config);
    ctx.rough = true;
    planned(ctx, judge, request)
}

fn planned(ctx: Context, judge: &dyn Judge, request: &Request) -> Advice {
    let (catalog, config) = (ctx.catalog, ctx.config);
    let mut eval = Evaluator::new(judge, config.threads, ctx.clock.anchors);
    let shape = Shape::new(catalog, &ctx.player, request.candidates.as_deref());
    let Decision {
        found,
        kept,
        searched,
    } = match &request.previous {
        Some(previous) => hold::decide(&ctx, &mut eval, &shape, previous, request),
        None => Decision {
            found: search(&ctx, &mut eval, &shape, &request.situation, None),
            kept: false,
            searched: true,
        },
    };
    let shop = shop(&ctx, &mut eval, &found.order);
    let timeline = ctx.timeline(&found.order, Opening::At(ctx.first_visit));
    let owned: Vec<u32> = ctx.player.owned.iter().map(|o| o.id).collect();
    // Without a search the match was not weighed again: the old state is still the one to beat.
    let previous = match &request.previous {
        Some(previous) if !searched => Previous {
            order: found.order.clone(),
            owned,
            ..previous.clone()
        },
        _ => Previous {
            order: found.order.clone(),
            minute: ctx.player.minute,
            earned: ctx.player.earned,
            owned,
            situation: request.situation.clone(),
        },
    };
    Advice {
        ready: timeline.completions().to_vec(),
        gain: found.value - found.idle,
        runner_up: found
            .runner_up
            .map(|(order, value)| (order, found.value - value)),
        order: found.order,
        shop,
        kept,
        previous,
        calls: eval.calls(),
    }
}
