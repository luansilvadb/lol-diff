//! States one fighter leaves on an enemy for its allies, or itself, to make use of.

/// Something that is on an enemy or not. The first six are read off the fight itself: every
/// control and slow, whoever it came from, puts them without being told to. The others are there
/// only while a `PacketEffect::Tag` put them.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd)]
pub enum Tag {
    /// Knocked up or pulled (`ControlKind::Airborne`).
    Airborne,
    /// Unable to act, in the air or not.
    Stunned,
    Rooted,
    /// Stunned, airborne or rooted.
    Immobilized,
    Slowed,
    /// Immobilized or slowed.
    Impaired,
    Poisoned,
    /// Anything else, by a number that whoever puts it and whoever reads it agree on. Two holders
    /// of the same number share the mark.
    Mark(u32),
}
