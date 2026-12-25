//! What each way of mattering in a fight is worth: the fight is fought again with one of them taken
//! away at a time, and who really won says how much of the difference was there in real life.
//!
//! The game is balanced: whoever has a lot of control does less damage for it. So a simulator that
//! is right gets about the same out of every one of them, and what gives too little or too much is
//! an error of its own. No champion and no item is told apart here.

mod parted;
mod strip;
mod strip_effects;
mod yields;

pub use parted::{parted, Parted};
pub use strip::without;
pub use yields::{yields, Yield, Yields};

/// A way for a fighter to matter. What is left when all of them are taken away is its damage to one
/// target and how much it takes to bring it down.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Channel {
    Area,
    OnHit,
    SelfHeal,
    SelfShield,
    AllyAid,
    AllyBoost,
    Slow,
    Control,
    Speed,
    Range,
    Shred,
    Execute,
    Untouched,
}

impl Channel {
    pub const ALL: [Channel; 13] = [
        Channel::Area,
        Channel::OnHit,
        Channel::SelfHeal,
        Channel::SelfShield,
        Channel::AllyAid,
        Channel::AllyBoost,
        Channel::Slow,
        Channel::Control,
        Channel::Speed,
        Channel::Range,
        Channel::Shred,
        Channel::Execute,
        Channel::Untouched,
    ];

    pub fn name(self) -> &'static str {
        match self {
            Channel::Area => "damage to more than one",
            Channel::OnHit => "effects on hit",
            Channel::SelfHeal => "own healing",
            Channel::SelfShield => "own shields",
            Channel::AllyAid => "healing and shields for allies",
            Channel::AllyBoost => "auras and boosts for allies",
            Channel::Slow => "slows",
            Channel::Control => "control",
            Channel::Speed => "speed and dashes",
            Channel::Range => "range",
            Channel::Shred => "less armor and magic resist",
            Channel::Execute => "executes and shares of health",
            Channel::Untouched => "not dying, revival, stasis",
        }
    }
}
