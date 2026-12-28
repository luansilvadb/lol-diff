use std::fmt;

/// Something a sheet says that the fighter does not carry, or carries on a guess.
#[derive(Clone, Debug, PartialEq)]
pub struct LeftOut {
    /// "R", "passive", or the item's or rune's name.
    pub from: String,
    pub what: String,
    pub why: Why,
    /// About how much it is: damage, health or seconds for amounts, a share for shares; 0 when
    /// the sheet gives no figure.
    pub size: f64,
    /// Only what this build takes leaves it out: the champion fights it when it builds another way.
    pub other_build: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Why {
    /// The sheet says it needs something else to happen, without a rule the simulator could read.
    Conditional,
    /// The sheet's figure for the best case; the ordinary one is in.
    BestCase,
    /// The sheet does not say what sets it off or how long it lasts; it is in, on a rule of thumb.
    Guessed,
    /// The simulator has no word for it.
    NoWord,
    /// Nothing in a fight between champions sets it off.
    OutsideFights,
    /// The sheet names a count nobody gave a figure for.
    UnknownCount,
    /// Past the simulator's limit of abilities or triggered effects.
    NoRoom,
    /// Another ability, or another use, of the same key is counted instead.
    OtherForm,
    /// Only an ally gets it, and the champion fights alone.
    NoAlly,
    /// What the sheet itself could not work out.
    Unresolved,
}

impl Why {
    /// Whether the effect is missing from the fighter, and not merely approximated.
    pub fn is_missing(self) -> bool {
        !matches!(self, Self::Guessed | Self::BestCase)
    }
}

impl LeftOut {
    pub(crate) fn new(from: impl Into<String>, what: impl Into<String>, why: Why, size: f64) -> Self {
        Self { from: from.into(), what: what.into(), why, size, other_build: false }
    }

    pub(crate) fn for_another_build(self, so: bool) -> Self {
        Self { other_build: so, ..self }
    }
}

impl fmt::Display for LeftOut {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}: {} ({:?}", self.from, self.what, self.why)?;
        if self.size != 0.0 {
            write!(f, ", about {:.4}", self.size)?;
        }
        f.write_str(")")
    }
}
