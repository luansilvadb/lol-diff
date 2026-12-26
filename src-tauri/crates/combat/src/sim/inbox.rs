use super::constants::MAX_SIDE;
use super::guard::Guard;
use crate::input::StateKind;

/// Everything aimed at one fighter during a step. All fighters act on the same picture of the
/// world and then receive at once.
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct Inbox {
    /// Damage after mitigation, by enemy.
    pub damage: [f64; MAX_SIDE],
    /// The part of `damage` that came from basic attacks, which life steal reads.
    pub attack_damage: [f64; MAX_SIDE],
    /// The magic part of `damage`, which magic-only shields take.
    pub magic: f64,
    /// The part of `damage` that would be wasted on a corpse instead of finding someone else.
    pub stays: f64,
    /// Damage that resistances and reductions took away.
    pub blocked: f64,
    /// Health paid as the price of the own side's abilities.
    pub cost: f64,
    pub stun: f64,
    pub root: f64,
    pub silence: f64,
    pub disarm: f64,
    pub airborne: f64,
    pub ground: f64,
    pub mana: f64,
    pub slow_seconds: f64,
    /// Sum of `share * seconds` of the slows.
    pub slow_weight: f64,
    pub slow_longest: f64,
    pub wound_seconds: f64,
    pub wound_longest: f64,
    pub shred: [f64; MAX_SIDE],
    /// By the ally that gave them.
    pub heal: [f64; MAX_SIDE],
    pub shield: [f64; MAX_SIDE],
    pub ward: [f64; MAX_SIDE],
    /// Sum of `amount * seconds` of the shields and of the wards.
    pub shield_weight: f64,
    pub ward_weight: f64,
    /// How many shields those are.
    pub shielded: f64,
    pub guard: Guard,
}

impl Inbox {
    /// Adds `part` of the crowd control and wounds in `other`.
    pub fn take_harm(&mut self, other: &Inbox, part: f64) {
        self.stun += part * other.stun;
        self.root += part * other.root;
        self.silence += part * other.silence;
        self.disarm += part * other.disarm;
        self.airborne += part * other.airborne;
        self.ground += part * other.ground;
        self.slow_seconds += part * other.slow_seconds;
        self.slow_weight += part * other.slow_weight;
        self.slow_longest = self.slow_longest.max(other.slow_longest);
        self.wound_seconds += part * other.wound_seconds;
        self.wound_longest = self.wound_longest.max(other.wound_longest);
    }
}

/// A modifier or a state someone puts on a fighter, applied when everyone has acted.
#[derive(Clone, Copy, Debug)]
pub(crate) enum Grant {
    Mod {
        to: usize,
        id: u16,
        size: f64,
        times: f64,
    },
    State {
        to: usize,
        kind: StateKind,
        seconds: f64,
        times: f64,
    },
    /// A spell shield used up against an ability.
    Blocked {
        to: usize,
        times: f64,
    },
    Cleanse {
        to: usize,
        airborne: bool,
        times: f64,
    },
    /// Cooldown given back to the abilities in the mask: seconds, or a share of what is left.
    Refund {
        to: usize,
        abilities: u16,
        share: bool,
        amount: f64,
        times: f64,
    },
    ClearDeferred {
        to: usize,
        times: f64,
    },
}
