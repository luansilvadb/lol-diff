//! What `coach matches` finds, as it is written down.

use coach::clashes::Score;
use coach::matches::{
    foretell, later, share, values, verdict, Bag, Equal, Foretold, Later, Read, Verdict,
};
use serde::Serialize;

/// What one half of the matches says.
#[derive(Serialize)]
pub struct Half {
    pub bags: usize,
    /// By `Equal::ALL`.
    pub verdicts: Vec<Verdict>,
    pub later: Vec<Later>,
}

#[derive(Serialize)]
pub struct Report {
    pub read: Read,
    /// Matches looked at.
    pub matches: usize,
    pub refused: usize,
    pub fit: Half,
    pub hidden: Half,
    pub foretold: Vec<(Equal, Foretold)>,
    /// How much of the raw defense is to be counted: by the half to fit to, the hidden one and
    /// both.
    pub defense: Vec<(Equal, [Option<Score>; 3])>,
}

impl Half {
    fn of(bags: &[&Bag], minutes: &[f64]) -> Half {
        let equal = Equal::ALL.iter();
        let mut after = Vec::new();
        if let [first, rest @ ..] = minutes {
            for &to in rest {
                after.extend(Equal::ALL.map(|equal| later(bags, (*first, to), equal)));
            }
        }
        Half {
            bags: bags.len(),
            verdicts: equal.map(|&equal| verdict(bags, minutes, equal)).collect(),
            later: after,
        }
    }
}

impl Report {
    /// `halves` are the one to fit to and the hidden one.
    pub fn of(
        read: Read,
        matches: usize,
        refused: usize,
        [fit, hidden]: [&[&Bag]; 2],
        minutes: &[f64],
    ) -> Report {
        let foretold = Equal::ALL.map(|equal| {
            let told = foretell(&values(fit, equal), &values(hidden, equal));
            (equal, told)
        });
        let both = [fit, hidden].concat();
        let defense = Equal::ALL.map(|equal| {
            let of = |bags: &[&Bag]| share(bags, equal);
            (equal, [of(fit), of(hidden), of(&both)])
        });
        Report {
            read,
            matches,
            refused,
            fit: Half::of(fit, minutes),
            hidden: Half::of(hidden, minutes),
            foretold: foretold.to_vec(),
            defense: defense.to_vec(),
        }
    }
}
