//! Mana or energy that comes back, as a row of the table says it: see `Mechanic::Restores`.

use gamedata::kit::{Slot, Trigger};

use crate::complement::values::{At, Name, Num};

const fn at(slot: Slot) -> At {
    match slot {
        Slot::P => "P",
        Slot::Q => "Q",
        Slot::W => "W",
        Slot::E => "E",
        Slot::R => "R",
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Restore {
    pub slot: Slot,
    pub on: &'static [Trigger],
    /// None where only a share of a cost comes back.
    pub amount: Option<(At, Name)>,
    pub of_missing: bool,
    pub per_enemy: bool,
    pub of_cost: Option<(Slot, Num)>,
    pub woven: bool,
    pub share: Num,
    pub every: Num,
    pub over: Num,
    pub ally: bool,
    /// How many of `on` it takes on one enemy, and within how many seconds.
    pub nth: Option<(Num, Num)>,
}

/// The plain one: all of the value `name` of that key at once, to the champion, every time `on`
/// happens.
pub const fn restore(slot: Slot, on: &'static [Trigger], name: Name) -> Restore {
    let (share, every, over) = (Num::Said(1), Num::Said(0), Num::Said(0));
    let amount = Some((at(slot), name));
    Restore {
        slot,
        on,
        amount,
        of_missing: false,
        per_enemy: false,
        of_cost: None,
        woven: false,
        share,
        every,
        over,
        ally: false,
        nth: None,
    }
}
