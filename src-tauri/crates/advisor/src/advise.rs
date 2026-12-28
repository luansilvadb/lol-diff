//! The one call the app makes: the path, what to buy now and what to remember for next time.

use crate::changes::{is_stray, Open};
use crate::hold::{self, Decision};
use crate::next::shop;
use crate::request::{Advice, Previous, Request};
use crate::search::{alternatives, finish, search, Context, Shape};
use crate::stage::Situation;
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

/// What the next question is compared with. The match as it was when something was last weighed is
/// still the one to beat, so that a slow drift adds up to an event.
fn remembered(catalog: &Catalog, now: Previous, before: &Previous, weighed: Open) -> Previous {
    // What was bought off the path is news until it is weighed.
    let seen = |id: &u32| !is_stray(catalog, before, *id);
    let owned = now.owned.iter().copied().filter(seen).collect();
    match weighed {
        Open::Everything => now,
        Open::Later => Previous {
            owned,
            situation: Situation {
                towers_down: now.situation.towers_down,
                ..before.situation.clone()
            },
            ..now
        },
        Open::Nothing => Previous {
            order: now.order,
            buy: now.buy,
            owned,
            ..before.clone()
        },
    }
}

fn planned(ctx: Context, judge: &dyn Judge, request: &Request) -> Advice {
    let (catalog, config) = (ctx.catalog, ctx.config);
    let mut eval = Evaluator::new(judge, config.threads, ctx.clock.anchors);
    let shape = Shape::new(catalog, &ctx.player, request);
    let Decision {
        mut found,
        kept,
        settled,
        swapped,
        weighed,
        begun,
    } = match &request.previous {
        Some(previous) => hold::decide(&ctx, &mut eval, shape, previous, request),
        None => Decision {
            found: search(&ctx, &mut eval, &shape, &request.situation, None),
            kept: false,
            settled: false,
            swapped: None,
            weighed: Open::Everything,
            begun: Vec::new(),
        },
    };
    // A recommendation that stays keeps its last places, and a sketch never gets to them.
    let filled = !(settled || ctx.rough);
    let fresh = Shape::new(catalog, &ctx.player, request);
    let situation = &request.situation;
    finish(&ctx, &mut eval, &fresh, situation, &mut found, filled);
    let second = found.runner_up.as_ref().map(|(order, _)| order.as_slice());
    let shown = [found.order.as_slice(), second.unwrap_or_default()];
    let also = alternatives(&ctx, &shown, &found.close);
    let shop = shop(&ctx, &mut eval, &found.order, &begun);
    let timeline = ctx.timeline(&found.order, Opening::At(ctx.first_visit));
    let previous = Previous {
        order: found.order.clone(),
        buy: shop.buy.clone(),
        minute: ctx.player.minute,
        earned: ctx.player.earned,
        owned: ctx.player.owned.iter().map(|o| o.id).collect(),
        situation: request.situation.clone(),
        reopened: false,
    };
    let previous = match &request.previous {
        Some(before) => remembered(catalog, previous, before, weighed),
        None => previous,
    };
    Advice {
        ready: timeline.completions().to_vec(),
        // What is told is what the fights say: how rare a choice is only weighs on the choosing.
        gain: found.value - found.idle + ctx.doubt(&found.order),
        runner_up: found
            .runner_up
            .map(|(order, value)| (order, found.value - value)),
        also,
        order: found.order,
        shop,
        kept,
        swapped,
        previous,
        calls: eval.calls(),
    }
}
