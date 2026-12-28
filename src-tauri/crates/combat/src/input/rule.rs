//! Rules that change how a fighter's own numbers work (`Effect::Rule`).

use super::{AllyPick, Counted, Filter, Formula, Heals, Strike};

#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub enum Rule {
    /// Extra ability haste for the abilities in the mask only (basic or ultimate haste). May be
    /// negative, to take the fighter's own haste off an item's active.
    Haste { abilities: u16, haste: f64 },
    /// These abilities' cooldowns lose `per_bonus` of themselves for each 100% of bonus attack
    /// speed, `at_most` at most.
    Tempo {
        abilities: u16,
        per_bonus: f64,
        at_most: f64,
    },
    /// For `seconds` after a cast of `by`, casts of those in `quieted` control nobody.
    Quiet { by: u8, quieted: u16, seconds: f64 },
    /// Deals `share` more of one kind of damage.
    Empower { share: f64, of: Filter },
    /// The on-hit effects apply again, at this share of their strength.
    OnHitAgain { share: f64 },
    /// One landing of any of `abilities` is `hits` of them on the same enemy, for the effects of the
    /// holder that keep a count per enemy (`EveryNth`, `NthBeside`, `Stored`).
    HitsMore { abilities: u16, hits: f64 },
    /// Each basic attack taken loses up to `flat`, never more than `at_most` of it.
    Block { flat: Formula, at_most: f64 },
    /// This share of the damage taken is dealt over `seconds` instead.
    Defer { share: f64, seconds: f64 },
    /// This share of the damage taken by the allies picked goes to the holder, while they are
    /// `within` of it.
    Redirect {
        share: f64,
        of: AllyPick,
        within: f64,
    },
    /// The holder is healed by this share of the damage the allies picked deal, while they are
    /// `within` of it.
    AllyVamp {
        share: f64,
        of: AllyPick,
        within: f64,
    },
    /// Healing past full health is kept as a shield, up to `cap`.
    Overheal { cap: Formula },
    /// `Effect::Revive` from a form the enemy can still kill: `health_share` to be hit while it
    /// does nothing for `delay` seconds, and it comes back with what is left of that.
    Hatch {
        health_share: f64,
        delay: f64,
        cooldown: f64,
    },
    /// Goes on for `seconds` after dying, out of everyone's reach, casting, attacking or both;
    /// `hits` go with each of those attacks or, without either, once at the end on those around.
    PastDeath {
        seconds: f64,
        casts: bool,
        attacks: bool,
        hits: Vec<Strike>,
        /// Attacks a second it then does, whatever it did alive and whatever changes that.
        attack_speed: Option<f64>,
    },
    Heals(Heals),
    /// The count of these events that sets every n-th off, on whomever it is, is `already` that far
    /// as the fight starts.
    ComesCounted { counted: Counted, already: f64 },
    /// An attack counts for only `share` of one toward the count of these events: a charged attack
    /// every so often is all that leaves a mark.
    AttacksCount { counted: Counted, share: f64 },
    /// A use of `ability` counts for `times` where something counts it: for every n-th, or as
    /// stacks on a target.
    CountsTimes { ability: u8, times: f64 },
}
