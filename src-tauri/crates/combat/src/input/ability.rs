use super::Packet;

/// Something a fighter casts: a champion ability or an item active.
#[derive(Clone, Debug, Default, PartialEq, PartialOrd)]
pub struct Ability {
    /// Seconds before ability haste; the first use is ready when the fight starts.
    pub cooldown: f64,
    /// Uses that can be stored; 0 counts as 1.
    pub charges: u8,
    pub mana_cost: f64,
    pub cast_time: f64,
    pub range: f64,
    /// Units per second; 0 for something that lands at once.
    pub projectile_speed: f64,
    pub shape: Shape,
    pub packets: Vec<Packet>,
    pub control: Option<Control>,
    pub slow: Option<Slow>,
    /// Distance the caster moves toward where it wants to be.
    pub dash: f64,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, PartialOrd)]
pub enum Shape {
    #[default]
    Single,
    /// Hits about `targets` enemies when that many are close enough.
    Area { targets: f64 },
}

#[derive(Clone, Copy, Debug, PartialEq, PartialOrd)]
pub struct Control {
    pub kind: ControlKind,
    pub seconds: f64,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd)]
pub enum ControlKind {
    /// No movement, attacks or casts; tenacity shortens it.
    Stun,
    /// The same, but tenacity does nothing (knock-ups, suppression).
    Airborne,
    Root,
    Silence,
}

#[derive(Clone, Copy, Debug, PartialEq, PartialOrd)]
pub struct Slow {
    /// Share of movement speed removed.
    pub share: f64,
    pub seconds: f64,
}
