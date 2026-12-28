//! Why that order: the value minute by minute and fight by fight. For development only.

use std::fmt;

use crate::advise::advise;
use crate::search::{idle, Context, FAR};
use crate::timeline::{Opening, Timeline};
use crate::value::memo::Evaluator;
use crate::{Catalog, Config, Judge, Request, Scene};

/// What each of these orders is worth, over buying nothing: the measure the search maximises.
pub fn appraise(
    catalog: &Catalog,
    judge: &dyn Judge,
    request: &Request,
    config: &Config,
    orders: &[Vec<u32>],
) -> Vec<f64> {
    let ctx = Context::new(catalog, request, config);
    let mut eval = Evaluator::new(judge, config.threads, ctx.clock.anchors);
    let nothing = idle(&ctx, &mut eval);
    let values = ctx.exact(&mut eval, orders);
    values.into_iter().map(|value| value - nothing).collect()
}

/// The match as it goes if `order` is followed from now on, the trips to base being those the
/// order was valued with.
pub fn follow(catalog: &Catalog, request: &Request, config: &Config, order: &[u32]) -> Timeline {
    let ctx = Context::new(catalog, request, config);
    ctx.timeline(order, Opening::At(ctx.first_visit))
}

/// `follow` far past the minutes an order is valued at, to when its last items come too.
pub fn follow_far(
    catalog: &Catalog,
    request: &Request,
    config: &Config,
    order: &[u32],
) -> Timeline {
    let ctx = Context::new(catalog, request, config);
    let (opening, until) = (Opening::At(ctx.first_visit), ctx.player.minute + FAR);
    Timeline::run(catalog, &ctx.player, order, opening, until)
}

#[derive(Clone, Debug)]
pub struct Row {
    pub minute: f64,
    /// Share of the whole value.
    pub weight: f64,
    pub scenes: [f64; 3],
    /// Seconds in each fight; nothing is asked for a scene that does not count.
    pub margins: [f64; 3],
    pub held: Vec<u32>,
}

#[derive(Clone, Debug)]
pub struct Explanation {
    pub order: Vec<u32>,
    pub gain: f64,
    /// The best path starting differently and how far behind it is.
    pub runner_up: Option<(Vec<u32>, f64)>,
    pub rows: Vec<Row>,
}

pub fn explain(
    catalog: &Catalog,
    judge: &dyn Judge,
    request: &Request,
    config: &Config,
) -> Explanation {
    let advice = advise(catalog, judge, request, config);
    let ctx = Context::new(catalog, request, config);
    let timeline = ctx.timeline(&advice.order, Opening::At(ctx.first_visit));
    let rows = ctx
        .clock
        .points
        .iter()
        .map(|point| {
            let held = timeline.held_at(catalog, point.minute);
            let margins = Scene::ALL.map(|scene| {
                if *scene.of(&point.scenes) <= 0.0 {
                    return 0.0;
                }
                let ask = |at: usize| {
                    let anchor = ctx.clock.anchors.get(at);
                    anchor.map_or(0.0, |&minute| judge.margin(&held, scene, minute))
                };
                ask(point.anchor) * (1.0 - point.blend) + ask(point.anchor + 1) * point.blend
            });
            Row {
                minute: point.minute,
                weight: point.weight,
                scenes: point.scenes,
                margins,
                held: held.items().iter().map(|item| item.id).collect(),
            }
        })
        .collect();
    Explanation {
        order: advice.order,
        gain: advice.gain,
        runner_up: advice.runner_up,
        rows,
    }
}

impl fmt::Display for Explanation {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        writeln!(f, "order {:?}, gain {:.3} s", self.order, self.gain)?;
        if let Some((order, behind)) = &self.runner_up {
            writeln!(f, "second {order:?}, {behind:.3} s behind")?;
        }
        writeln!(
            f,
            "minute weight | weight x margin: lane, encounter, team | held"
        )?;
        for row in &self.rows {
            write!(f, "{:6.1} {:6.3} |", row.minute, row.weight)?;
            for (share, margin) in row.scenes.iter().zip(row.margins) {
                write!(f, " {share:.2}x{margin:<7.2}")?;
            }
            writeln!(f, "| {:?}", row.held)?;
        }
        Ok(())
    }
}
