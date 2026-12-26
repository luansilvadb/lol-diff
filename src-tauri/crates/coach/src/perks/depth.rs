//! How closely pages are looked at: a table of two hundred builds cannot take the time one match does.

/// How much of the search to do.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Depth {
    /// Minutes the match is cut at: each piece is looked at once.
    pub cuts: &'static [f64],
    /// Pages valued whole after the first look, and pairs of the second tree tried with each.
    pub pages: usize,
    pub pairs: usize,
    /// Keystones whose page is improved piece by piece.
    pub keystones: usize,
    /// How many of those get all the rounds, shards and spells too: the others only show which
    /// one leads.
    pub told: usize,
    /// Rounds of improvement each one gets at most.
    pub rounds: usize,
    /// Whether a single look, where most of the match is, tells what each rune brings alone.
    pub glance: bool,
}

impl Depth {
    /// To know which pages are worth a closer look: the lanes, the fights around them, the end.
    pub const FIRST: Depth = Depth {
        cuts: &[0.0, 7.0, 16.0, 60.0],
        pages: 14,
        pairs: 3,
        keystones: 2,
        told: 2,
        // The second look goes on from here for as long as it helps.
        rounds: 1,
        glance: true,
    };
    /// For the table: only the best page is wanted.
    pub const TABLE: Depth = Depth {
        keystones: 3,
        told: 1,
        rounds: 2,
        ..Depth::FIRST
    };
    /// To see whether a page still stands, or something next to it is better by now.
    pub const TOUCH: Depth = Depth {
        rounds: 1,
        ..Depth::TABLE
    };
    /// To choose: three looks at the lanes, where most of a page's worth is, one when teams begin to
    /// meet and one at the end.
    pub const LAST: Depth = Depth {
        cuts: &[0.0, 3.5, 8.0, 14.0, 21.0, 60.0],
        rounds: 4,
        ..Depth::FIRST
    };
}
