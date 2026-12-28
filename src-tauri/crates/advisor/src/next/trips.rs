//! How the path and the next fights come out if a given basket is bought now.

use crate::search::Context;
use crate::timeline::{Bag, Opening};
use crate::value::clock::Point;
use crate::value::memo::Evaluator;
use crate::value::profile::{stock, values, Profile};

pub(super) struct Trip {
    pub bag: Bag,
    pub sold: Vec<u32>,
    pub left: f64,
    /// The whole path, and only the fights before the next trip.
    pub path: f64,
    pub near: f64,
}

pub(super) fn trips(
    ctx: &Context,
    eval: &mut Evaluator,
    order: &[u32],
    baskets: &[Vec<u32>],
) -> Vec<Trip> {
    let openings: Vec<(&[u32], Opening<'_>)> = baskets
        .iter()
        .map(|basket| (order, Opening::Now(basket)))
        .collect();
    let paths = ctx.valued(eval, &openings);
    let mut trips = Vec::new();
    let mut profiles = Vec::new();
    for (basket, mut path) in baskets.iter().zip(paths) {
        let timeline = ctx.timeline(order, Opening::Now(basket));
        let bag = timeline.after_opening().cloned().unwrap_or_default();
        // The list is bought along the path already chosen: how rare that one is says nothing
        // about which part of it to buy first.
        path.doubt = 0.0;
        profiles.push(path);
        profiles.push(next_fights(ctx, eval, &bag));
        trips.push(Trip {
            bag,
            sold: timeline.sold_at_opening().to_vec(),
            left: timeline.gold_left(),
            path: 0.0,
            near: 0.0,
        });
    }
    for (trip, pair) in trips.iter_mut().zip(values(eval, &profiles).chunks(2)) {
        if let [path, near] = pair {
            (trip.path, trip.near) = (*path, *near);
        }
    }
    trips
}

/// What this inventory is worth in the fights right ahead.
fn next_fights(ctx: &Context, eval: &mut Evaluator, bag: &Bag) -> Profile {
    let mut near = Profile::default();
    if let Some(first) = ctx.clock.points.first() {
        let point = Point {
            anchor: 0,
            blend: 0.0,
            ..*first
        };
        let player = &ctx.player;
        let held = bag.held(ctx.catalog, player.lane, player.ranged, point.minute);
        near.add(stock(ctx.catalog, eval, held), &point, 1.0);
    }
    near
}
