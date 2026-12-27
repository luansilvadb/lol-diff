//! Every limit of the robot, in one place.

use std::time::Duration;

use gamedata::Champion;

/// Share of the published items that may disappear. A patch removes a handful; more than one in
/// twenty points to a source that lost data or a change in the shop filter.
pub const MAX_ITEMS_REMOVED: f64 = 0.05;

/// How far one champion stat, item price, item stat or item effect may move between releases.
/// Balance patches change numbers by tens of percent; a doubling or halving is a rework worth a
/// look, or a number read wrong.
pub const MAX_RATIO: f64 = 2.0;

/// Share of the champions that may have a text emptied. Riot now and then leaves one blank; one
/// in ten means a locale file came broken.
pub const MAX_CHAMPIONS_WITH_EMPTIED_TEXTS: f64 = 0.10;

/// Share of the records carrying some optional data (play rates, ability scaling, secondary
/// positions, own archetypes, item effects and their numbers) that may come without it. A patch
/// reworks a few; more than one in ten means a source arrived with less than it holds.
pub const MAX_COVERAGE_LOST: f64 = 0.10;

/// Share of the usual builds that may be left behind. A large patch moves some; a quarter of them
/// points to data that is wrong (prices, effects) rather than rebalanced.
pub const MAX_BUILDS_CHANGED: f64 = 0.25;
/// A published build is left behind when it is worth less than this share of the new one. Many are
/// nearly tied: worked out again from rates a few percent apart, two in three name another item
/// among the first three, but only one in fourteen is worth less than this.
pub const MIN_WORTH_KEPT: f64 = 0.85;

/// Share of the champions that may have one base stat at zero. The champions without mana have no
/// mana stats, and they are fewer than one in five; nine in ten means the number is read wrong.
pub const MAX_CHAMPIONS_WITH_A_ZEROED_STAT: f64 = 0.90;
/// Fewer champions than this say nothing about such a share.
pub const MIN_CHAMPIONS_TO_TELL: usize = 20;

/// Share of the champions, or of the items, that may come without a combat sheet. A patch now and
/// then brings one the reading does not know; more than one in twenty means the reading broke.
pub const MAX_SHEETS_MISSING: f64 = 0.05;

/// How far the times one ability lands, or its damage, may move between releases. Sheets are read
/// from the game's formulas, where a rework can double a number; several times as much is more
/// likely read wrong.
pub const MAX_SHEET_RATIO: f64 = 3.0;

/// Share of a champion's games, in %, from which a lane is one it is played in: it must have a usual
/// build there. Below that the app goes by another lane's.
const PLAYED: f64 = 1.0;

pub(crate) fn played(champion: &Champion, lane: &str) -> bool {
    champion.position_rates.as_ref().and_then(|rates| rates.get(lane)).is_some_and(|&rate| rate >= PLAYED)
}

/// Q, W, E and R; the passive is apart.
pub const SPELLS: usize = 4;

/// Tries of one request before it counts as failed, with a short pause between them.
pub const ATTEMPTS: u32 = 3;
pub const RETRY_PAUSE: Duration = Duration::from_millis(500);

/// How long a source may stay unreachable before a run fails: patch days and CDN hiccups pass on
/// their own within hours.
pub const OUTAGE_GRACE: Duration = Duration::from_secs(24 * 60 * 60);

/// How often an idle robot says it is alive, in the index's `checked_at`: often enough to see that it
/// stopped, rare enough to be one commit a day. The app tells the player nothing about it.
pub const PULSE: Duration = Duration::from_secs(24 * 60 * 60);

/// Releases that can be rolled back to; older files are removed.
pub const KEPT_RELEASES: usize = 10;

/// Reasons of one code told apart from each other. A patch that jumps or breaks something names a
/// handful; beyond this the flood is one problem, and what the robot remembers stays small.
pub const MAX_SUBJECTS: usize = 50;

/// The least time between two runs failing for the same problem, so that a source that goes
/// back and forth does not fill the owner's mailbox.
pub const WARNING_GAP: Duration = Duration::from_secs(24 * 60 * 60);
