//! Who did what with which part of their kit. The simulation is generic over this, so that when
//! no explanation is asked for, none of it is compiled in.

use super::constants::MAX_UNITS;
use crate::outcome::Source;

pub(crate) trait Ledger {
    const ACTIVE: bool;
    fn add(&mut self, _unit: usize, _source: Source, _deed: Deed, _amount: f64) {}
    /// Keeps `counts` of what was written since the last call, as what each side loses counts; the
    /// second side starts at unit `split`. Damage is brought to what each unit really `dealt`,
    /// overkill left out.
    fn commit(&mut self, _split: usize, _counts: [f64; 2], _dealt: &[f64; MAX_UNITS]) {}
}

#[derive(Clone, Copy)]
pub(crate) enum Deed {
    Damage,
    Aid,
    Mitigated,
    Control,
}

pub(crate) struct NoLedger;

impl Ledger for NoLedger {
    const ACTIVE: bool = false;
}

#[derive(Clone, Copy, Default)]
pub(crate) struct Line {
    pub step: [f64; 4],
    pub total: [f64; 4],
}

#[derive(Default)]
pub(crate) struct Book {
    pub units: [Vec<(Source, Line)>; MAX_UNITS],
}

impl Ledger for Book {
    const ACTIVE: bool = true;

    fn add(&mut self, unit: usize, source: Source, deed: Deed, amount: f64) {
        if amount <= 0.0 {
            return;
        }
        let lines = &mut self.units[unit];
        let at = lines
            .iter()
            .position(|(s, _)| *s == source)
            .unwrap_or_else(|| {
                lines.push((source, Line::default()));
                lines.len() - 1
            });
        lines[at].1.step[deed as usize] += amount;
    }

    fn commit(&mut self, split: usize, counts: [f64; 2], dealt: &[f64; MAX_UNITS]) {
        let damage = Deed::Damage as usize;
        for (i, (lines, &real)) in self.units.iter_mut().zip(dealt).enumerate() {
            let side = usize::from(i >= split);
            let (given, kept) = (counts[1 - side], counts[side]);
            // By `Deed`: damage and control are done to the other side.
            let counts = [given, kept, kept, given];
            let written: f64 = lines.iter().map(|(_, line)| line.step[damage]).sum();
            let applied = if written > 0.0 { real / written } else { 0.0 };
            for (_, line) in lines {
                line.step[damage] *= applied;
                for ((total, step), counts) in line.total.iter_mut().zip(line.step).zip(counts) {
                    *total += step * counts;
                }
                line.step = [0.0; 4];
            }
        }
    }
}
