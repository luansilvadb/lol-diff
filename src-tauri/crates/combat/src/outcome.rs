use std::fmt;

/// How a scene went, seen by "my" team.
#[derive(Clone, Debug, PartialEq)]
pub struct Outcome {
    /// How much more the fight is expected to cost the other side than mine, in seconds:
    /// twenty for each death. Positive means my side comes out ahead.
    pub margin: f64,
    /// For reading only, not part of the margin: seconds my side needs to take down the other if
    /// nobody leaves. A side still standing at the end counts as falling at the pace so far.
    pub time_to_kill: f64,
    /// The same for the other side taking down mine.
    pub time_to_die: f64,
    /// Contributions, in the order the fighters were given.
    pub mine: Vec<Contribution>,
    pub theirs: Vec<Contribution>,
}

impl Outcome {
    /// Whether everything in it is a number.
    pub(crate) fn in_numbers(&self) -> bool {
        let each = |c: &Contribution| {
            [
                c.damage_dealt,
                c.damage_absorbed,
                c.damage_prevented,
                c.control_seconds,
                c.deaths,
                c.attacks,
                c.casts,
                c.seconds,
            ]
        };
        let all = self.mine.iter().chain(&self.theirs).flat_map(each);
        let mut all = all.chain([self.margin, self.time_to_kill, self.time_to_die]);
        all.all(f64::is_finite)
    }
}

/// What one fighter did while both teams were standing, each part counted by the chance of the
/// fight having lasted that long.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Contribution {
    pub damage_dealt: f64,
    /// Damage it took, which is damage its team did not.
    pub damage_absorbed: f64,
    /// Damage its resistances removed, plus what its shields and heals gave back, to anyone.
    pub damage_prevented: f64,
    /// Seconds of stun, root, silence and disarm it put on enemies.
    pub control_seconds: f64,
    /// Chance of having died before the fight was over, 0..=1.
    pub deaths: f64,
    /// Basic attacks it made and abilities it used by key, while alive.
    pub attacks: f64,
    pub casts: f64,
    /// Seconds it was in the fight and alive, counted from the first blow it gave or took. They are
    /// denser than those of a match, where people walk and wait between blows too: what can be held
    /// against real fights is a whole fight, never a second of it.
    pub seconds: f64,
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
/// Counted by the chance of the fight lasting that long, like the contributions.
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
    /// More than `MAX_CASTS` abilities and actives, or `MAX_TRIGGERED` triggered effects, on a
    /// fighter.
    TooManyAbilities,
    /// What came in was so far from any fight that no number came out.
    NotANumber,
}

impl fmt::Display for SimError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::EmptySide => "a side has no fighters",
            Self::TooManyFighters => "a side has more than five fighters",
            Self::TooManyAbilities => "a fighter has more abilities or triggered effects than fit",
            Self::NotANumber => "the fight has no answer in numbers",
        })
    }
}

impl std::error::Error for SimError {}
