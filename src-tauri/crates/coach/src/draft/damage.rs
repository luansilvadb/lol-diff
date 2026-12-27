//! Whether all the damage of a team is of one type.

use gamedata::DamageType;

/// The type a champion deals, from its sheet. None for one nobody knows.
pub type Damage<'a> = &'a dyn Fn(&str) -> Option<DamageType>;

/// Seats whose damage tells, in the order of `LANES`: all but the support. What the support deals
/// changes nothing in real matches: with the other four alike, a team loses as much with a mage
/// there as without one.
pub(super) const DEALERS: usize = 4;

/// The type all of them deal. None as soon as one deals the other type, or is not known.
pub(super) fn only(types: impl IntoIterator<Item = Option<DamageType>>) -> Option<DamageType> {
    let mut types = types.into_iter();
    let first = types.next()??;
    types.all(|one| one == Some(first)).then_some(first)
}
