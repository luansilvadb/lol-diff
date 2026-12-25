//! What the knobs of the simulator are worth in real fights: how much it then adds to gold, levels
//! and numbers. Being right by itself is not asked of it: a simulator that only counted gold would
//! be, and would teach nothing about items.

use std::collections::BTreeMap;

use combat::Tuning;
use fighters::Sheets;

use super::bout::Bout;
use super::field::{Field, Said};
use super::models::models;
use super::read::{each, Reading, Told};
use super::score::loss;
use crate::parallel;
use crate::typical::Typical;

/// Fights kept with everybody on the field. A few thousand fit; all of a folder do not.
pub struct Fields {
    fights: Vec<(Bout, Field)>,
    /// The match of each fight, as a place from 0 on.
    matches: Vec<usize>,
    count: usize,
    threads: usize,
}

/// Fights handed to a thread at a time.
const PART: usize = 64;

impl Fields {
    pub fn read(data: (&Sheets, &Typical), reading: &Reading) -> Result<(Fields, Told), String> {
        let usual = Tuning::default();
        let (fights, told) = each(data, reading, &|bout, field| {
            // Whoever cannot be fought with one set of knobs cannot with any.
            let said = field.fight(&usual).map_err(|e| e.to_string())?;
            Ok((bout.said(said), field))
        })?;
        let mut places: BTreeMap<u32, usize> = BTreeMap::new();
        for (bout, _) in &fights {
            let next = places.len();
            places.entry(bout.game).or_insert(next);
        }
        let fields = Fields {
            matches: fights.iter().map(|(bout, _)| places[&bout.game]).collect(),
            count: places.len(),
            fights,
            threads: reading.threads,
        };
        Ok((fields, told))
    }

    pub fn matches(&self) -> usize {
        self.count
    }

    pub fn fights(&self) -> usize {
        self.fights.len()
    }

    /// The fights as they go with each of these sets of knobs.
    fn fought(&self, sets: &[Tuning]) -> Vec<Vec<Bout>> {
        let starts = (0..self.fights.len()).step_by(PART);
        let parts: Vec<(usize, usize)> = (0..sets.len())
            .flat_map(|set| starts.clone().map(move |start| (set, start)))
            .collect();
        let mut done = parallel::map(self.threads, &parts, |&(set, start)| -> Vec<Said> {
            let here = self.fights.iter().skip(start).take(PART);
            // None is refused: see `read`.
            here.map(|(_, field)| field.fight(&sets[set]).unwrap_or_default())
                .collect()
        })
        .into_iter();
        let each = sets.iter().map(|_| {
            let said = done.by_ref().take(starts.len()).flatten();
            let bouts = self.fights.iter().map(|(bout, _)| bout.clone());
            bouts
                .zip(said)
                .map(|(bout, said)| bout.said(said))
                .collect()
        });
        each.collect()
    }

    /// By match, how much less the simulator adds than it does today with each set of knobs: 0 is
    /// as much, 1 is nothing at all, below 0 is more. A match with more fights counts for more.
    pub fn losses(&self, sets: &[Tuning]) -> Vec<Vec<f64>> {
        let mut all = vec![Tuning::default()];
        all.extend_from_slice(sets);
        let gains = parallel::map(self.threads, &self.fought(&all), |bouts| {
            let mut gains = vec![0.0; self.count];
            for ((bout, said), &at) in bouts.iter().zip(models(bouts)).zip(&self.matches) {
                gains[at] += loss(said.known, bout.won()) - loss(said.both, bout.won());
            }
            gains
        });
        let today: f64 = gains[0].iter().sum::<f64>() / self.count.max(1) as f64;
        // Where today it adds nothing, there is no measure to go by but a small one.
        let unit = today.max(1e-3);
        let told = gains.iter().skip(1);
        told.map(|one| one.iter().map(|gain| (today - gain) / unit).collect())
            .collect()
    }
}
