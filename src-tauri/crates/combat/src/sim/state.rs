use super::channeling::Owed;
use super::constants::MAX_SIDE;
use super::guard::Guard;
use super::memory::Burning;
use super::mend::Reserve;
use super::pool::Shields;
use super::timers::Timers;
use super::veil::Veil;
use crate::input::ControlKind;

/// Where a slow and Grievous Wounds stand among what holds someone back.
pub(crate) const SLOW: usize = 7;
pub(crate) const WOUND: usize = 8;
pub(crate) const HOLDS: usize = 9;
/// Where the egg of a second life the enemy can still take stands, past every `StateKind`.
pub(crate) const EGG: usize = 10;

/// What changes on a fighter from step to step (abilities and effects keep their own memory).
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct State {
    pub health: f64,
    pub mana: f64,
    /// Shields that take any damage, and shields that only take magic damage.
    pub shields: Shields,
    pub wards: Shields,
    /// Healing received and not yet needed.
    pub mending: Reserve,
    /// Shields up since before the fight, which do not fade: any damage, and magic only.
    pub barrier: f64,
    pub magic_barrier: f64,
    /// Seconds left of each `ControlKind`, by its position, then of the slow and of the wound. What
    /// is in the air counts as stunned too.
    pub holds: Timers<HOLDS>,
    pub slow_share: f64,
    /// Seconds left of each `StateKind`, by its position, then of the egg.
    pub kinds: Timers<11>,
    /// Spell shields.
    pub veil: Veil,
    /// Shred stacks each enemy put here.
    pub shred: Timers<MAX_SIDE>,
    /// Bonus health held right now, on top of the sheet's.
    pub extra: f64,
    /// Damage still to be taken, put off by a defense.
    pub deferred: Burning,
    /// What makes the next hits on it do less.
    pub guard: Guard,
    /// Health lost per second over the last step, net of healing.
    pub losing: f64,
    /// What the healing of others spared it of losing during that step.
    pub spared: f64,
    /// What was taken during the last step.
    pub felt: Felt,
    /// Seconds of attacking that casting still has to take, and swings owed to the next step.
    pub busy: f64,
    pub extra_swings: f64,
    /// Seconds of casting that are left of the long casts begun.
    pub casting: Burning,
    /// The same of those it has to stand still for.
    pub planted: Burning,
    /// Channels still to be over if nobody stopped any, the share of them that goes on, and how surely
    /// somebody stopped it during the last step.
    pub channels: Burning,
    pub unbroken: f64,
    pub stopped: f64,
    /// What channels have pending of the time above, which alone is lost when they are stopped.
    pub broken: Owed,
    /// In how many of the fights it still stands, once something that would have kept it up was not
    /// ready in the others. `health` is the mean over all of them.
    pub up: f64,
    /// In how many of the fights the stasis it is in was not ready, and it is still there.
    pub stayed: f64,
    /// The part of `health` that is in stasis in the other fights, which what lands on the ones
    /// who stayed must not touch.
    pub shelter: f64,
    /// Seconds it acted for after leaving the fight part of the way through a step, given back by
    /// staying idle once it returns.
    pub owed: f64,
    /// Seconds it was out of reach in the second half of the step it left in, for which whoever was
    /// busy with it has still to walk on.
    pub missed: f64,
    /// How surely it has given or taken a blow, and the seconds since the first.
    pub begun: f64,
    pub engaged: f64,
    /// All there was to lose so far, in bars: what it came in with, what it got back and the damage
    /// its shields took.
    pub pool: f64,
}

impl State {
    /// Seconds it still has of a control.
    #[inline]
    pub fn held(&self, by: ControlKind) -> f64 {
        self.holds.left[by as usize]
    }

    /// Seconds in which it can do nothing, asleep or not.
    pub fn stunned(&self) -> f64 {
        self.held(ControlKind::Stun)
            .max(self.held(ControlKind::Sleep))
    }

    pub fn slowed(&self) -> f64 {
        self.holds.left[SLOW]
    }

    /// Over the fights in which it is there to be seen: its health in each of them, out of the
    /// whole bar of `max`.
    pub fn standing_share(&self, health: f64, max: f64) -> f64 {
        let among = if self.shelter > 0.0 { self.stayed } else { 1.0 };
        (health - self.shelter) / (max * self.up * among).max(1.0e-9)
    }
}

#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct Felt {
    pub damage: f64,
    pub magic: f64,
    pub attacks: f64,
    /// How many shields it gained, and enemy abilities that came at it.
    pub shielded: f64,
    pub landing: f64,
}
