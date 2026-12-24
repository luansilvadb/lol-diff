//! Why a number or a text of an item could not be worked out. No number is made up for it.

use std::fmt;

#[derive(Clone, Debug, PartialEq)]
pub enum Unsolved {
    /// A formula, part or stat of a kind this code does not know: the game added something.
    UnknownType(String),
    /// Anything else: a name nothing answers to, a value that only exists during a match.
    Other(String),
}

impl fmt::Display for Unsolved {
    fn fmt(&self, out: &mut fmt::Formatter) -> fmt::Result {
        match self {
            Self::UnknownType(what) => write!(out, "unknown {what}"),
            Self::Other(why) => out.write_str(why),
        }
    }
}
