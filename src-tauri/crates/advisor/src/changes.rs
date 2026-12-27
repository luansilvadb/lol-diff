//! What happened since the last answer, and how much of it that may change.

use crate::catalog::Kind;
use crate::economy::income::gold_at;
use crate::lane::Lane;
use crate::request::Previous;
use crate::stage::{pressure, Situation};
use crate::timeline::Player;
use crate::Catalog;

/// Swing of the gold difference between the teams that counts, and the share it has to be of what a
/// team usually has by then: what wins every fight early on is one kill among many later.
const LEAD_SWING: f64 = 1500.0;
const LEAD_SHARE: f64 = 0.06;
const LANES: [Lane; 5] = [
    Lane::Top,
    Lane::Jungle,
    Lane::Middle,
    Lane::Bottom,
    Lane::Support,
];
/// Change in how many times as many encounters as usual there are that counts.
const PRESSURE_SWING: f64 = 0.2;
/// After this many minutes what comes later is weighed again whatever happened.
const STALE: f64 = 5.0;

/// How much of the path may change.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Open {
    Nothing,
    /// All but the next item.
    Later,
    Everything,
}

/// Whether this was bought off the path since the last answer: neither in it nor a part of it.
pub(crate) fn is_stray(catalog: &Catalog, previous: &Previous, id: u32) -> bool {
    use Kind::{BasicBoots, Boots, BootsUpgrade, Component, Finished};
    let kind = catalog.kind(id);
    let bought = matches!(
        kind,
        Some(Finished | Boots | BootsUpgrade | BasicBoots | Component)
    );
    let planned = |&target: &u32| target == id || catalog.uses(target, id);
    bought && !previous.owned.contains(&id) && !previous.order.iter().any(planned)
}

/// Time and gold are in no event: they always go up, and would change the path all the time.
pub(crate) fn opened(
    catalog: &Catalog,
    player: &Player,
    situation: &Situation,
    previous: &Previous,
) -> Open {
    let then = &previous.situation;
    let strayed = player
        .owned
        .iter()
        .any(|o| is_stray(catalog, previous, o.id));
    // Both as seen now: the same lead means less and less as everyone gets richer.
    let hunted = pressure(&situation.leads, player.minute);
    let before = pressure(&then.leads, player.minute);
    let team: f64 = LANES.map(|lane| gold_at(lane, player.minute)).iter().sum();
    let swing = LEAD_SWING.max(team * LEAD_SHARE);
    if previous.reopened
        || strayed
        || situation.enemy_items > then.enemy_items
        || (situation.gold_lead - then.gold_lead).abs() >= swing
        || (hunted - before).abs() >= PRESSURE_SWING
    {
        return Open::Everything;
    }
    let stale = !(previous.minute..previous.minute + STALE).contains(&player.minute);
    if stale || situation.towers_down != then.towers_down {
        Open::Later
    } else {
        Open::Nothing
    }
}
