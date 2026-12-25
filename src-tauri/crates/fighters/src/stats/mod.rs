//! Attributes: what the champion has at its level, what the gear adds and how the two become the
//! final numbers of a `combat::Stats`.

mod assemble;
mod bag;
mod body;
mod finish;
mod rule;

pub(crate) use bag::Bag;
pub(crate) use body::Body;
pub(crate) use finish::{finish, Sources, ADAPTIVE_ATTACK_DAMAGE};
pub(crate) use rule::{CritRule, How, Pace, Rule};
