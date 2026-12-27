//! How somebody ranks up their abilities.

use crate::known::Seat;
use crate::skills::{finished_first, going_for, Ranks};
use crate::typical::Build;

/// The ranks of someone's abilities.
#[derive(Clone, Debug, PartialEq)]
pub(crate) enum Skills {
    /// These now, where anybody saw them, and by this order from there on.
    Going {
        seen: Option<Ranks>,
        order: String,
        /// The basic ability known to be finished before the others: by the points spent, or by
        /// what was chosen for the match. The usual order says nothing of what this one does.
        first: Option<usize>,
    },
    /// These at any level, to be weighed.
    Fixed(Ranks),
}

impl Skills {
    /// Those of someone who goes by `build`.
    pub fn usual(build: Option<&Build>) -> Skills {
        Skills::Going {
            seen: None,
            order: build.map(|build| build.skills.clone()).unwrap_or_default(),
            first: None,
        }
    }

    /// Those of someone in `seat`, who goes by `build` where no order was chosen.
    pub fn of(seat: &Seat, build: &Build) -> Skills {
        let chosen = || finished_first(seat.skills.as_deref()?);
        Skills::Going {
            seen: seat.ranks,
            order: seat.skills.as_ref().unwrap_or(&build.skills).clone(),
            first: seat.ranks.and_then(going_for).or_else(chosen),
        }
    }

    pub fn first(&self) -> Option<usize> {
        match self {
            Skills::Going { first, .. } => *first,
            Skills::Fixed(_) => None,
        }
    }
}

impl Default for Skills {
    fn default() -> Self {
        Skills::usual(None)
    }
}
