//! Fights every pair of picks, with and against each other.

use fighters::Sheets;

use super::bench::{Bench, Told};
use super::clock::Often;
use super::company::{place, Company, Field};
use super::stand::Stand;
use super::table::{DraftTable, Pick, Scenes};
use crate::book::Book;
use crate::known::{rate, LANES};
use crate::parallel;
use crate::typical::{lane_name, Typical};

/// Teams of company each pair is met in. With five the numbers follow those of two at 0.96 to 0.99,
/// and take more than twice as long.
const TEAMS: usize = 2;

/// Every champion in every lane the table has a build for, lane by lane.
fn picks(book: &Book, typical: &Typical) -> Vec<Pick> {
    let mut out = Vec::new();
    for lane in LANES {
        let name = lane_name(lane);
        let here = typical
            .builds
            .iter()
            .filter(|(_, lanes)| lanes.contains_key(name));
        out.extend(here.filter_map(|(id, _)| {
            Some(Pick {
                champion: id.clone(),
                lane: name.to_string(),
                rate: rate(book.champion(id)?, lane),
            })
        }));
    }
    out
}

/// Whoever stands for each lane, on the field.
fn cast(book: &Book, typical: &Typical) -> Field {
    let mut out = Field::new();
    for lane in LANES {
        for one in typical.cast(lane) {
            if let Some(stand) = Stand::of(book, &one.champion, lane) {
                out.insert((one.champion.clone(), place(lane)), stand);
            }
        }
    }
    out
}

/// What one pick comes to among the usual people of every lane: over all its fights, whoever they
/// are against. Every lane that shares a scene with it tells the same, each by its own fights.
fn usual(picks: &[Pick], row: &[Told]) -> Scenes {
    let mut lanes = Scenes::default();
    let mut sums = Scenes::default();
    for lane in LANES {
        let here = || {
            picks
                .iter()
                .zip(row)
                .filter(|(pick, _)| pick.lane() == lane)
        };
        let games: f64 = here().map(|(pick, _)| pick.rate).sum();
        for scene in 0..sums.len() {
            if games > 0.0 && here().any(|(_, told)| told.all[scene] != 0.0) {
                let sum: f64 = here().map(|(pick, told)| pick.rate * told.all[scene]).sum();
                sums[scene] += sum / games;
                lanes[scene] += 1.0;
            }
        }
    }
    std::array::from_fn(|scene| sums[scene] / f64::max(lanes[scene], 1.0))
}

/// The table of pairs of these builds. A minute or so on six threads.
pub fn measure(sheets: &Sheets, typical: &Typical, threads: usize) -> DraftTable {
    let book = &Book::new(sheets, typical);
    let all = picks(book, typical);
    let stands = parallel::map(threads, &all, |pick| {
        Stand::of(book, &pick.champion, pick.lane())
    });
    let known = all.into_iter().zip(stands);
    let known = known.filter_map(|(pick, stand)| Some((pick, stand?)));
    let (picks, stands): (Vec<Pick>, Vec<Stand>) = known.unzip();
    let field = cast(book, typical);
    let situation = book.usual();
    let bench = Bench {
        company: Company::new(typical, &field, TEAMS),
        often: LANES.map(|lane| Often::of(lane, &situation)),
        teams: TEAMS,
    };
    let count = picks.len();
    let pairs = (0..count).flat_map(|one| (one..count).map(move |other| (one, other)));
    let pairs: Vec<(usize, usize)> = pairs.collect();
    let told = parallel::map(threads, &pairs, |&(one, other)| {
        let [one, other] = [one, other].map(|at| (&stands[at], picks[at].lane()));
        let beside = (one.1 != other.1).then(|| bench.beside(one, other));
        (bench.against(one, other), beside.unwrap_or_default())
    });
    let mut rows = vec![vec![Told::default(); count]; count];
    let mut table = DraftTable::of(typical.patch.clone(), picks);
    for (&(one, other), (foes, mates)) in pairs.iter().zip(told) {
        for (me, them, side) in [(one, other, 0), (other, one, 1)] {
            rows[me][them] = foes[side];
            table.set(false, me, them, foes[side].there);
            table.set(true, me, them, mates[side].there);
        }
    }
    for (me, row) in rows.iter().enumerate() {
        let base = usual(&table.picks, row);
        table.set_base(me, base);
    }
    table
}
