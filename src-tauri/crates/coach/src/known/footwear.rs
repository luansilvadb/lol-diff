//! Magical Footwear, the rune that brings the basic boots for nothing and keeps its owner from
//! buying any until then.

use advisor::{Catalog, Owned};
use fighters::Sheets;
use gamedata::gear::{Condition, RuneSheet};

use super::{spent, Seat};

pub(crate) const MAGICAL_FOOTWEAR: u32 = 8304;
/// Minutes sooner the pair comes for each takedown: `SecondsSoonerPerTakedown` of the game's own
/// data, 45 in the rune's text too. The sheets only keep the minute it comes at.
pub(crate) const SOONER: f64 = 0.75;
/// The clock that is read runs a little behind the inventory, or ahead of it. A pair that is not
/// there this long after its minute is not on its way any more.
const LATE: f64 = 0.25;

/// The minute it comes to whoever takes nobody down.
pub(crate) fn full_wait(rune: &RuneSheet) -> Option<f64> {
    let mut conditions = rune.pieces.iter().flat_map(|piece| &piece.conditions);
    conditions.find_map(|condition| match condition {
        Condition::AfterMinutes(minutes) => Some(*minutes),
        _ => None,
    })
}

/// Whether the game sells no boots at `minute` to whoever brought `runes`, holds none and took this
/// many down.
pub fn waits_for_boots(sheets: &Sheets, runes: &[u32], takedowns: u32, minute: f64) -> bool {
    let boots = FreeBoots::of(sheets, runes, Some([takedowns, 0, 0]));
    boots.due.is_some_and(|due| minute < due + LATE)
}

/// The boots that somebody does not pay for, if any.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) struct FreeBoots {
    /// The minute they come.
    pub due: Option<f64>,
    /// Whether the rune was seen, and not only taken for the usual one.
    seen: bool,
}

impl FreeBoots {
    /// Those of whoever brought `runes`. Without a score nobody was taken down.
    pub fn of(sheets: &Sheets, runes: &[u32], score: Option<[u32; 3]>) -> FreeBoots {
        let brought = runes.contains(&MAGICAL_FOOTWEAR);
        let rune = sheets
            .runes()
            .find(|rune| brought && rune.id == MAGICAL_FOOTWEAR);
        let [kills, _, assists] = score.unwrap_or_default();
        let sooner = SOONER * (f64::from(kills) + f64::from(assists));
        FreeBoots {
            due: rune
                .and_then(full_wait)
                .map(|wait| (wait - sooner).max(0.0)),
            seen: false,
        }
    }

    /// Those of a seat, whose page is the `usual` one where nobody saw it.
    pub fn of_seat(sheets: &Sheets, seat: &Seat, usual: &[u32]) -> FreeBoots {
        let boots = FreeBoots::of(sheets, seat.runes.as_deref().unwrap_or(usual), seat.score);
        // Only a page read whole has its shards: one made up around a keystone comes without them.
        let seen = seat.runes.is_some() && seat.shards.is_some();
        FreeBoots { seen, ..boots }
    }

    /// The minute they come, while whoever holds `owned` at `minute` still waits for them.
    pub fn awaited(self, catalog: &Catalog, minute: f64, owned: &[Owned]) -> Option<f64> {
        let shod = owned.iter().any(|one| catalog.is_boots(one.id));
        self.due.filter(|due| !shod && minute < due + LATE)
    }

    /// Gold that `ids`, held at `minute`, took: a pair that came for nothing cost none, by itself or
    /// inside of another.
    pub fn paid(
        self,
        catalog: &Catalog,
        minute: f64,
        mut ids: impl Iterator<Item = u32> + Clone,
    ) -> f64 {
        let spent = spent(catalog, ids.clone());
        // The game sold none before: a pair seen with the rune began with the free one, whenever it
        // came. Somebody else's, sooner than it is due, may only say that they brought another rune.
        let came = self.due.is_some_and(|due| self.seen || due <= minute);
        let shod = came && ids.any(|id| catalog.is_boots(id));
        let free = catalog.basic_boots().filter(|_| shod);
        (spent - free.map_or(0.0, |id| catalog.price(id))).max(0.0)
    }
}
