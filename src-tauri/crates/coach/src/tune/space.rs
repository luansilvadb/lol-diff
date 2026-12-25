//! The knobs as the search sees them: each one a place from 0 to 1 along its range, so that a
//! step means the same for all of them. Nothing here knows what any knob is for.

use combat::{Tuning, KNOBS};

#[derive(Clone, Debug, PartialEq)]
pub struct Range {
    pub name: String,
    pub least: f64,
    pub most: f64,
    /// The value the model has now.
    pub start: f64,
}

impl Range {
    pub(super) fn value(&self, place: f64) -> f64 {
        self.least + (self.most - self.least) * place
    }

    pub(super) fn place(&self, value: f64) -> f64 {
        let width = (self.most - self.least).max(f64::MIN_POSITIVE);
        ((value - self.least) / width).clamp(0.0, 1.0)
    }
}

/// The knobs of `combat`, whatever they are today.
pub fn model() -> Vec<Range> {
    let now = Tuning::default();
    let knobs = KNOBS.iter().enumerate();
    knobs
        .map(|(at, knob)| Range {
            name: knob.name.to_string(),
            least: knob.least,
            most: knob.most,
            start: now.get(at),
        })
        .collect()
}

/// One value for each of `model()`, in its order.
pub fn tuning(values: &[f64]) -> Tuning {
    let mut tuning = Tuning::default();
    for (at, value) in values.iter().enumerate() {
        tuning.set(at, *value);
    }
    tuning
}
