//! Searches the values of the simulator's knobs that make simulated fights look most like real
//! ones, and says how far to believe them. Nobody looks at builds here, and nothing is changed:
//! the answer is for a person to read. For development only.

mod bench;
mod evolve;
mod space;
mod ties;

pub use space::{model, tuning, Range};

use bench::{mean, values, worse, Bench, Known};
use evolve::search;
use ties::ties;

use crate::draw::Draw;
use crate::parallel;

/// How far a match, by its number, is from what really happened with these values of the knobs.
pub type Loss<'a> = dyn Fn(usize, &[f64]) -> f64 + Sync + 'a;

/// The same for every match at once, for each of several sets of values: for errors that cannot be
/// told a match at a time.
pub type Losses<'a> = dyn Fn(&[Vec<f64>]) -> Vec<Vec<f64>> + 'a;

#[derive(Clone, Copy, Debug)]
pub struct Effort {
    pub seed: u64,
    /// Parts the matches are dealt into; each one is hidden once from a search of its own.
    pub folds: usize,
    /// Sets tried in each round, and how many of the best go on to the next.
    pub population: usize,
    pub parents: usize,
    pub rounds: usize,
    pub threads: usize,
}

impl Default for Effort {
    fn default() -> Self {
        Effort {
            seed: 1,
            folds: 4,
            population: 24,
            parents: 6,
            rounds: 10,
            threads: 12,
        }
    }
}

/// What the search has to say about one knob.
#[derive(Clone, Debug, PartialEq)]
pub struct Verdict {
    pub range: Range,
    /// The best value over all the matches; the model's own where they ask for no other.
    pub found: f64,
    /// Values that do as well as the best one, the other knobs held still.
    pub ties: (f64, f64),
    /// The lowest and the highest value found while part of the matches was hidden.
    pub folds: (f64, f64),
    /// Matches it would take to define it; `None` when these see no difference at all.
    pub needed: Option<f64>,
}

/// Mean error with the model as it is and with what was found.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Change {
    pub before: f64,
    pub after: f64,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Tuned {
    /// What the matches support: `found` if its gain is also there in hidden matches, else the
    /// values the model has now.
    pub values: Vec<f64>,
    pub knobs: Vec<Verdict>,
    /// Over the matches each search saw, and over the ones hidden from it.
    pub used: Change,
    pub hidden: Change,
    pub stands: bool,
}

impl Tuned {
    /// The best value of every knob, hold it in hidden matches or not.
    pub fn found(&self) -> Vec<f64> {
        self.knobs.iter().map(|knob| knob.found).collect()
    }

    /// Whether any of them is not the one the model has.
    pub fn moved(&self) -> bool {
        self.knobs.iter().any(|knob| knob.found != knob.range.start)
    }
}

/// `matches` is how many there are to ask `loss` about. The same question gets the same answer on
/// any number of threads.
pub fn tune(ranges: &[Range], matches: usize, loss: &Loss, effort: &Effort) -> Tuned {
    let losses = |sets: &[Vec<f64>]| {
        let games = 0..matches;
        let all = sets
            .iter()
            .flat_map(|set| games.clone().map(move |game| (game, set)));
        let all: Vec<(usize, &Vec<f64>)> = all.collect();
        let mut done =
            parallel::map(effort.threads, &all, |(game, set)| loss(*game, set)).into_iter();
        let each = sets.iter().map(|_| done.by_ref().take(matches).collect());
        each.collect()
    };
    tune_together(ranges, matches, &losses, effort)
}

/// `tune`, asking about all the matches at once.
pub fn tune_together(ranges: &[Range], matches: usize, losses: &Losses, effort: &Effort) -> Tuned {
    let known = Known::default();
    let bench = |games: Vec<usize>| Bench {
        ranges,
        losses,
        known: &known,
        games,
    };
    let all = bench((0..matches).collect());
    let found = search(&all, effort);
    let start = all.start();
    let order = Draw::new(effort.seed).shuffled(matches);
    let folds = effort.folds.min(matches);
    let (mut used, mut before, mut after) = (Vec::new(), Vec::new(), Vec::new());
    let mut places = Vec::new();
    for fold in 0..folds {
        let (hidden, seen): (Vec<usize>, Vec<usize>) =
            (0..matches).partition(|at| at % folds == fold);
        let of = |places: Vec<usize>| places.into_iter().map(|at| order[at]).collect();
        let best = search(&bench(of(seen)), effort);
        let both = bench(of(hidden)).try_all(vec![start.clone(), best.places.clone()]);
        before.extend_from_slice(&both[0].losses);
        after.extend_from_slice(&both[1].losses);
        used.push(mean(&best.losses));
        places.push(best.places);
    }
    let stands = worse(&after, &before);
    let knobs = ranges.iter().enumerate().map(|(knob, range)| {
        let ties = ties(&all, &found, knob);
        let of = |pick: fn(f64, f64) -> f64| {
            let all = places.iter().map(|p: &Vec<f64>| p[knob]);
            range.value(all.reduce(pick).unwrap_or(start[knob]))
        };
        Verdict {
            range: range.clone(),
            found: range.value(found.places[knob]),
            ties: (range.value(ties.least), range.value(ties.most)),
            folds: (of(f64::min), of(f64::max)),
            needed: ties.needed,
        }
    });
    Tuned {
        values: values(ranges, if stands { &found.places } else { &start }),
        knobs: knobs.collect(),
        // Every match is hidden once, so these are all of them, as the model is.
        used: Change {
            before: mean(&before),
            after: mean(&used),
        },
        hidden: Change {
            before: mean(&before),
            after: mean(&after),
        },
        stands,
    }
}
