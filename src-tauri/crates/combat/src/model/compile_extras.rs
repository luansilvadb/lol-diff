//! The effects that add attackers or repeat hits: armed weapons, units and echoes.

use super::lower::Against;
use super::offense::{Extra, Offense};
use super::sanitize::{number, positive};
use crate::input::Effect;

pub(crate) fn lower(effect: &Effect, source: u8, ctx: &Against, offense: &mut Offense) {
    let lasting = |seconds: f64| number(seconds, 0.25, 120.0);
    let extra = match effect {
        Effect::WhileReady { ability, hits } => Extra::WhileReady {
            source,
            ability: *ability,
            hits: ctx.hits(hits),
        },
        Effect::Armed {
            ability,
            held,
            flight_seconds,
            hits,
        } => Extra::Armed {
            source,
            ability: *ability,
            held: f64::from((*held).max(1)),
            flight: lasting(*flight_seconds),
            hits: ctx.hits(hits),
        },
        Effect::Proxy {
            ability,
            max,
            seconds,
            hits,
            replaces_attacks,
            interval,
            on_hit,
        } => Extra::Proxy {
            source,
            ability: *ability,
            max: f64::from((*max).max(1)),
            seconds: ctx.felt(lasting(*seconds)),
            hits: ctx.hits(hits),
            replaces: *replaces_attacks,
            per_second: (positive(*interval) > 0.0).then(|| 1.0 / number(*interval, 0.05, 120.0)),
            on_hit: number(*on_hit, 0.0, 10.0),
        },
        Effect::Echo {
            ability,
            copied,
            seconds,
            hits,
        } => Extra::Echo {
            source,
            ability: *ability,
            copied: *copied,
            seconds: ctx.felt(lasting(*seconds)),
            hits: ctx.hits(hits),
        },
        _ => return,
    };
    offense.extras.push(extra);
}
