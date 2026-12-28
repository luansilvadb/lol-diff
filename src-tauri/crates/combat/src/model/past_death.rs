//! What a unit goes on doing once dead: see `sim::haunt`.

use super::payload::Hit;

#[derive(Clone, Debug)]
pub(crate) struct PastDeath {
    pub source: u8,
    pub seconds: f64,
    pub casts: bool,
    pub attacks: bool,
    pub hits: Vec<Hit>,
    pub attack_speed: Option<f64>,
}
