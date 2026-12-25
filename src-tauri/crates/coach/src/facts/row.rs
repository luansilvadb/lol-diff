//! The simulator's error in one measure, next to those of guesses that know nothing of fights.

use serde::Serialize;

use super::Replay;
use crate::parallel;

/// Mean errors of a measure, in parts of 1.
#[derive(Clone, Debug, Serialize)]
pub struct Row {
    pub measure: String,
    pub simulator: f64,
    /// Guessing the same for everyone.
    pub even: f64,
    /// Guessing the average of the lane in all the other matches.
    pub lane: f64,
    /// What a perfect simulator would still be off by, a few deaths falling to anyone by chance.
    pub luck: Option<f64>,
    /// How far players are from an even share, simulated and real. A simulator that is often wrong
    /// can lower its error by making everybody alike: that shows here.
    pub spread: [f64; 2],
}

/// One figure of one player.
pub(super) struct Sample {
    pub game: usize,
    /// What the average of the lane is taken over.
    pub key: usize,
    pub simulated: f64,
    pub real: f64,
    pub even: f64,
}

pub(super) fn mean(values: impl Iterator<Item = f64>) -> Option<f64> {
    let (sum, count) = values.fold((0.0, 0usize), |(sum, count), v| (sum + v, count + 1));
    (count > 0).then(|| sum / count as f64)
}

pub(super) fn row(measure: &str, samples: &[Sample], luck: Option<f64>) -> Row {
    let error = |guess: &dyn Fn(&Sample) -> f64| {
        mean(samples.iter().map(|s| (guess(s) - s.real).abs())).unwrap_or(0.0)
    };
    // The match itself is kept out of its own average, or the guess would have seen the answer.
    let lane = |sample: &Sample| {
        let others = samples
            .iter()
            .filter(|s| s.key == sample.key && s.game != sample.game);
        mean(others.map(|s| s.real)).unwrap_or(sample.even)
    };
    let apart = |figure: &dyn Fn(&Sample) -> f64| {
        mean(samples.iter().map(|s| (figure(s) - s.even).abs())).unwrap_or(0.0)
    };
    Row {
        measure: measure.to_string(),
        simulator: error(&|s| s.simulated),
        even: error(&|s| s.even),
        lane: error(&lane),
        luck,
        spread: [apart(&|s| s.simulated), apart(&|s| s.real)],
    }
}

/// The mean error left by drawing that many deaths from the very shares the team ended with.
pub(super) fn luck(replays: &[Replay]) -> Option<f64> {
    let all = replays.iter().flat_map(|replay| {
        let shares = replay.real[2].iter().enumerate();
        shares.filter_map(|(seat, share)| {
            let share = (*share)?;
            let drawn = share * (1.0 - share) / replay.deaths[seat / 5];
            Some((drawn * std::f64::consts::FRAC_2_PI).sqrt())
        })
    });
    mean(all)
}

/// The kinds of damage, over the matches whose file tells them.
pub(super) fn kinds(replays: &[Replay], threads: usize) -> Option<Row> {
    let told: Vec<&Replay> = replays.iter().filter(|r| r.kinds.is_some()).collect();
    let all = parallel::map(threads, &told, |r| r.simulated_kinds().zip(r.kinds));
    let mut samples = Vec::new();
    for (game, (simulated, real)) in all.into_iter().flatten().enumerate() {
        for (seat, (simulated, real)) in simulated.iter().zip(real).enumerate() {
            samples.extend((0..3).map(|kind| Sample {
                game,
                key: seat % 5 * 3 + kind,
                simulated: simulated[kind],
                real: real[kind],
                even: 1.0 / 3.0,
            }));
        }
    }
    (!samples.is_empty()).then(|| row("kind of damage", &samples, None))
}
