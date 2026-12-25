use super::unit::Unit;

/// What a fighter's abilities and effects remember from step to step.
#[derive(Clone, Debug, Default)]
pub(crate) struct Memory {
    pub casts: Vec<CastMemory>,
    /// Stored uses of each after-cast effect.
    pub procs: Vec<f64>,
    pub stacks: Vec<f64>,
    /// How far each one-time effect has happened, 0..=1.
    pub lifelines: Vec<f64>,
    pub stasis: Vec<f64>,
    pub revived: f64,
}

#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct CastMemory {
    pub charge: f64,
    /// Share of one use's damage over time still to land, and the seconds it has left.
    pub burning: f64,
    pub burn_left: f64,
    /// Empowered basic attacks waiting.
    pub empowered: f64,
}

impl Memory {
    /// Everything ready, nothing stacked.
    pub fn new(unit: &Unit) -> Self {
        Self {
            casts: unit
                .casts
                .iter()
                .map(|cast| CastMemory {
                    charge: cast.stored,
                    ..CastMemory::default()
                })
                .collect(),
            procs: vec![1.0; unit.perks.after_cast.len()],
            stacks: vec![0.0; unit.perks.stacks.len()],
            lifelines: vec![0.0; unit.perks.lifelines.len()],
            stasis: vec![0.0; unit.perks.stasis.len()],
            revived: 0.0,
        }
    }
}
