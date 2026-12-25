use std::fmt;

/// How a scene went, seen by "my" team.
#[derive(Clone, Debug, PartialEq)]
pub struct Outcome {
    /// Seconds my side needs to take down the other.
    pub time_to_kill: f64,
    /// Seconds the other side needs to take down mine.
    pub time_to_die: f64,
    /// `time_to_die - time_to_kill`: positive means my side wins, by that much fighting.
    pub margin: f64,
    /// Contributions, in the order the fighters were given.
    pub mine: Vec<Contribution>,
    pub theirs: Vec<Contribution>,
}

/// What one fighter did while both teams were standing.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Contribution {
    pub damage_dealt: f64,
    /// Damage it took, which is damage its team did not.
    pub damage_absorbed: f64,
    /// Damage its resistances removed, plus what its shields and heals gave back, to anyone.
    pub damage_prevented: f64,
    /// Seconds of stun, root, silence and disarm it put on enemies.
    pub control_seconds: f64,
}

/// What part of a fighter's kit did something.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord)]
pub enum Source {
    /// Plain attacks.
    #[default]
    Attack,
    /// By position in `Fighter::abilities`.
    Ability(usize),
    /// By position in `Fighter::effects`.
    Effect(usize),
    /// Armor, magic resistance, and states that let no damage through.
    Defense,
    /// Regeneration, life steal and omnivamp.
    Sustain,
}

/// What one source of one fighter did in a scene, for finding out why something was worth more.
/// Damage is counted as sent, before overkill.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Part {
    pub mine: bool,
    /// Position in the list the fighter came in.
    pub fighter: usize,
    pub source: Source,
    pub damage: f64,
    /// Heals and shields given.
    pub aid: f64,
    /// Damage it kept from landing on its own fighter.
    pub mitigated: f64,
    pub control_seconds: f64,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SimError {
    EmptySide,
    /// More than five fighters on a side.
    TooManyFighters,
    /// More than twelve abilities and actives, or twelve triggered effects, on a fighter.
    TooManyAbilities,
}

impl fmt::Display for SimError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::EmptySide => "a side has no fighters",
            Self::TooManyFighters => "a side has more than five fighters",
            Self::TooManyAbilities => "a fighter has more than twelve abilities",
        })
    }
}

impl std::error::Error for SimError {}
