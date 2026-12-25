//! Reads a folder of fights, a line at a time: all of them do not fit in memory at once.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use combat::Tuning;
use fighters::Sheets;

use super::bout::{bout, Bout, There};
use super::field::Field;
use super::files::{files, lines};
use super::record::Clash;
use crate::book::Book;
use crate::parallel;
use crate::typical::Typical;

/// Things the sheets of today no longer have that were only parts, potions and wards: a fight is
/// not lost for want of them. Anything else nobody knows may have been a whole item.
const SMALL: [u32; 6] = [2010, 2421, 2422, 3105, 3599, 4638];

/// What came of reading.
#[derive(Clone, Debug, Default)]
pub struct Told {
    pub read: usize,
    /// Why fights were left out, and how many for each reason.
    pub left_out: BTreeMap<String, usize>,
    /// How often each item without a sheet was seen.
    pub unknown: BTreeMap<u32, usize>,
}

impl Told {
    fn join(&mut self, other: Told) {
        self.read += other.read;
        for (why, count) in other.left_out {
            *self.left_out.entry(why).or_default() += count;
        }
        for (id, count) in other.unknown {
            *self.unknown.entry(id).or_default() += count;
        }
    }
}

/// Whether everything finished that anybody held has a sheet; what has none is counted.
fn known(book: &Book, clash: &Clash, told: &mut Told) -> bool {
    let mut whole = true;
    for id in clash.players.iter().flat_map(|one| &one.items) {
        if book.catalog.get(*id).is_none() {
            *told.unknown.entry(*id).or_default() += 1;
            whole &= SMALL.contains(id);
        }
    }
    whole
}

/// Every fight of the matches asked for, turned into something by `make`.
pub(super) fn each<R: Send>(
    (sheets, typical): (&Sheets, &Typical),
    reading: &Reading,
    make: &(dyn Fn(Bout, Field) -> Result<R, String> + Sync),
) -> Result<(Vec<R>, Told), String> {
    let book = Book::new(sheets, typical);
    let one = |path: &PathBuf| -> Result<(Vec<R>, Told), String> {
        let (mut out, mut told) = (Vec::new(), Told::default());
        lines(path, &mut |line| {
            let clash: Clash = serde_json::from_str(line).map_err(|e| e.to_string())?;
            if !(reading.takes)(clash.game) {
                return Ok(());
            }
            told.read += 1;
            let made = if known(&book, &clash, &mut told) {
                bout(&book, &clash, reading.there).and_then(|(bout, field)| make(bout, field))
            } else {
                Err("holds an item that has no sheet any more".to_string())
            };
            match made {
                Ok(one) => out.push(one),
                Err(why) => *told.left_out.entry(why).or_default() += 1,
            }
            Ok(())
        })?;
        Ok((out, told))
    };
    let (mut all, mut told) = (Vec::new(), Told::default());
    for part in parallel::map(reading.threads, &files(reading.folder)?, one) {
        let (some, more) = part?;
        all.extend(some);
        told.join(more);
    }
    Ok((all, told))
}

/// Which fights are read, and how.
#[derive(Clone, Copy)]
pub struct Reading<'a> {
    pub folder: &'a Path,
    pub there: There,
    /// Whether a match, by its number, is wanted.
    pub takes: &'a (dyn Fn(u32) -> bool + Sync),
    pub threads: usize,
}

/// The fights of a folder with what the simulator, its knobs so set, says of each.
pub fn bouts(
    data: (&Sheets, &Typical),
    reading: &Reading,
    tuning: &Tuning,
) -> Result<(Vec<Bout>, Told), String> {
    each(data, reading, &|bout, field| {
        let said = field.fight(tuning).map_err(|e| e.to_string())?;
        Ok(bout.said(said))
    })
}
