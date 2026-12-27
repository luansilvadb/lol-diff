#[derive(Clone, Copy, Debug, PartialEq, PartialOrd)]
pub struct Control {
    pub kind: ControlKind,
    pub seconds: f64,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd)]
pub enum ControlKind {
    /// No movement, attacks or casts; tenacity shortens it. Also charm, fear, taunt.
    Stun,
    /// The same, but tenacity does nothing (knock-ups, pulls, suppression).
    Airborne,
    Root,
    Silence,
    /// No basic attacks (disarm, blind).
    Disarm,
    /// No dashes or blinks.
    Ground,
    /// A stun that the next damage ends.
    Sleep,
}

/// A slow that changes over time is written as its average, or as several.
#[derive(Clone, Copy, Debug, PartialEq, PartialOrd)]
pub struct Slow {
    /// Share of movement speed removed.
    pub share: f64,
    pub seconds: f64,
}

/// What a hit of an effect leaves besides damage.
#[derive(Clone, Debug, Default, PartialEq, PartialOrd)]
pub struct Crowd {
    pub controls: Vec<Control>,
    pub slows: Vec<Slow>,
}
