//! What a takedown sets off: bonuses that wait for one, and a count that it fills at once.

use combat::{Effect, Event, Packet};
use gamedata::kit::{Boost, Trigger};

use super::PASSIVE;
use crate::context::Ctx;
use crate::kit::{boost, hits};

/// The bonuses each takedown gives, for their own time or else for `seconds`. Another one renews
/// them: a second takedown while the first one's last is not counted twice.
pub(super) fn raise(ctx: &Ctx, boosts: &[Boost], seconds: f64, rank: u8) -> Option<Effect> {
    let given = boosts.iter().filter_map(|raised| {
        let lasts = boost::seconds(ctx, raised.duration.as_ref(), rank, seconds);
        boost::timed(ctx, PASSIVE, raised, rank, lasts)
    });
    hits::whenever(Event::Takedown, 0.0, given.collect())
}

/// What the whole of a count gives, given at once by a takedown that is among what it counts.
pub(super) fn fill(counted: &[Trigger], given: &[Packet]) -> Option<Effect> {
    let among = counted.contains(&Trigger::Takedown);
    among.then(|| hits::whenever(Event::Takedown, 0.0, given.to_vec())).flatten()
}
