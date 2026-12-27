//! Makes the table of strength from matches already played (`coach strength`).
//!
//! Half of the matches are hidden. How to count is chosen, and a first table made, from the other
//! half only; then the hidden ones are looked at once, to tell whether who faces whom is worth
//! keeping in each lane and how good the table is. The table that is kept counts every match, the
//! same way.

mod ahead;
mod choose;
mod confirm;
mod field;
mod gold;
mod played;
mod proof;
mod sums;
mod table;
mod told;
mod wins;

pub use ahead::{ahead, Ahead};
pub use choose::Choice;
pub use confirm::{Confirmed, Kept};
pub use played::{first_side, Played};
pub use proof::{prove, Guessed, Proof};
pub use told::Told;

use super::damage::Damage;
use super::strength::Strength;
use field::Field;

/// The table, and how it came to be.
#[derive(Clone, Debug)]
pub struct Made {
    pub table: Strength,
    pub choice: Choice,
    /// By lane, what who faces whom adds in the hidden matches.
    pub confirmed: [Confirmed; 5],
    /// The table of one half against the other.
    pub proof: Proof,
}

/// The champions of a lane need this many matches that say nothing before least squares holds.
const HARDLY: f64 = 1.0;

/// What each champion won in these matches alone, pulled towards the usual by nothing: with its
/// margin, it is what other lists are held against.
pub(crate) fn plain(played: &[&Played], damage: Damage, half_life: f64) -> Strength {
    let choice = Choice {
        half_life,
        wins: HARDLY,
        gold: HARDLY,
        pairs: [HARDLY; 5],
    };
    let none = Kept {
        gold: false,
        wins: false,
    };
    table::table(&Field::new(played, damage), &choice, &[none; 5])
}

/// `draw` tells which half is hidden.
pub fn measure(played: &[Played], damage: Damage, draw: u64, threads: usize) -> Made {
    let (hidden, open): (Vec<&Played>, Vec<&Played>) =
        played.iter().partition(|one| one.is_hidden(draw));
    let side = first_side(&open);
    let field = Field::new(&open, damage);
    let choice = choose::choose(&field, threads);
    let tried = table::table(&field, &choice, &[Kept::ALL; 5]);
    let confirmed = confirm::confirm(&tried, side, &hidden, damage);
    let kept = confirmed.map(|one| one.kept());
    let proof = prove(&table::table(&field, &choice, &kept), side, &hidden, damage);
    let every: Vec<&Played> = played.iter().collect();
    Made {
        table: table::table(&Field::new(&every, damage), &choice, &kept),
        choice,
        confirmed,
        proof,
    }
}
