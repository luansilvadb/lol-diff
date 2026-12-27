//! The effects that count something: cycles, stacks on a target, marks, burns and magazines.

use super::lower::Against;
use super::offense::{Burn, Cycle, Magazine, Mark, Offense, Stored};
use super::sanitize::number;
use super::sanitize_words::bonus;
use crate::input::{Crowd, Effect};

pub(crate) fn lower(effect: &Effect, source: u8, ctx: &Against, offense: &mut Offense) {
    let lasting = |seconds: f64| number(seconds, 0.25, 120.0);
    match effect {
        Effect::EveryNth {
            counted,
            every,
            per_target,
            hits,
            per_stack,
            crowd,
        } => {
            let n = f64::from((*every).max(1));
            // The k-th event of a cycle deals `per_stack` k-1 times: this is the mean per event.
            let mean = (n - 1.0) * (n - 2.0).max(0.0) / (2.0 * n);
            let mut before = ctx.hits(per_stack);
            for hit in &mut before {
                hit.amount = hit.amount.scaled(mean);
            }
            offense.cycles.push(Cycle {
                source,
                counted: *counted,
                every: n,
                already: 0.0,
                per_target: *per_target,
                attack_share: 1.0,
                beside: 0.0,
                hits: ctx.hits(hits),
                per_stack: before,
                crowd: ctx.snare(crowd),
            });
        }
        Effect::NthBeside(nth) => offense.cycles.push(Cycle {
            source,
            counted: nth.counted,
            every: f64::from(nth.every.max(1)),
            already: 0.0,
            per_target: true,
            attack_share: 1.0,
            beside: number(nth.targets, 0.0, 5.0),
            hits: ctx.hits(&nth.hits),
            per_stack: Vec::new(),
            crowd: ctx.snare(&Crowd::default()),
        }),
        Effect::Stored {
            counted,
            max,
            release,
            while_held,
            first,
            each,
            at_max,
        } => {
            let (first, each) = (ctx.hits(first), ctx.hits(each));
            let spends = first.iter().chain(&each).any(|h| !h.amount.is_nothing());
            offense.stored.push(Stored {
                source,
                counted: *counted,
                max: f64::from((*max).max(1)),
                release: *release,
                while_held: ctx.hits(while_held),
                first,
                each,
                at_max: bonus(at_max),
                bursts: release.is_none() && spends,
            });
        }
        Effect::Mark {
            applied,
            spent,
            seconds,
            hits,
            crowd,
        } => offense.marks.push(Mark {
            source,
            applied: *applied,
            spent: *spent,
            seconds: ctx.felt(lasting(*seconds)),
            hits: ctx.hits(hits),
            crowd: ctx.snare(crowd),
        }),
        Effect::Burn {
            applied,
            seconds,
            hits,
        } => offense.burns.push(Burn {
            source,
            applied: *applied,
            seconds: lasting(*seconds),
            hits: ctx.hits(hits),
        }),
        Effect::Magazine {
            shots,
            reload_seconds,
            last,
        } => {
            offense.magazine = Some(Magazine {
                source,
                shots: f64::from((*shots).max(1)),
                reload: ctx.felt(number(*reload_seconds, 0.0, 30.0)),
                last: ctx.hits(last),
            });
        }
        _ => {}
    }
}
