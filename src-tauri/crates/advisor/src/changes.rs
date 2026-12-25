//! Whether anything happened since the last answer that could change it.

use crate::catalog::Kind;
use crate::economy::income::projected_gold;
use crate::request::Previous;
use crate::stage::{danger, Situation};
use crate::timeline::Player;
use crate::Catalog;

/// Swing of the gold difference between the teams that counts.
const LEAD_SWING: f64 = 1500.0;
/// Change in the chance of being caught that counts.
const DANGER_SWING: f64 = 0.2;
/// My gold this far off its own projection, both as a share and in gold, counts.
const INCOME_SHARE: f64 = 0.12;
const INCOME_GOLD: f64 = 600.0;
/// After this many minutes the last answer is weighed again whatever happened.
const STALE: f64 = 5.0;

pub(crate) fn something_happened(
    catalog: &Catalog,
    player: &Player,
    situation: &Situation,
    previous: &Previous,
) -> bool {
    let then = &previous.situation;
    // A finished item bought off the path.
    let strayed = player.owned.iter().any(|o| {
        matches!(
            catalog.kind(o.id),
            Some(Kind::Finished | Kind::Boots | Kind::BootsUpgrade)
        ) && !previous.owned.contains(&o.id)
            && !previous.order.contains(&o.id)
    });
    let expected = projected_gold(player.lane, previous.minute, previous.earned, player.minute);
    let off_income = (player.earned - expected).abs() >= INCOME_GOLD.max(expected * INCOME_SHARE);
    strayed
        || off_income
        || situation.towers_down != then.towers_down
        || situation.enemy_items > then.enemy_items
        || (situation.gold_lead - then.gold_lead).abs() >= LEAD_SWING
        || (danger(&situation.threats) - danger(&then.threats)).abs() >= DANGER_SWING
        || !(previous.minute..previous.minute + STALE).contains(&player.minute)
}
