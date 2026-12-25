use super::payload::Payload;
use crate::input::{AllyPick, Channel, Condition, Event};
use crate::outcome::Source;

/// An ability ready to run.
#[derive(Clone, Debug, Default)]
pub(crate) struct Cast {
    /// The ability or effect it is credited to.
    pub by: Source,
    /// Uses regained per second.
    pub recharge: f64,
    pub stored: f64,
    pub mana_cost: f64,
    pub cast_time: f64,
    /// Seconds one use takes to come out: the smoothing that keeps burst continuous.
    pub window: f64,
    /// Farthest a target can be, dash included.
    pub range: f64,
    pub dash: f64,
    /// Distance it moves the caster away.
    pub retreat: f64,
    /// Enemies hit at once.
    pub area: f64,
    /// Casts that one use counts as (its recasts included).
    pub casts: f64,
    pub payload: Payload,
    /// Set for what can be walked out of.
    pub shot: Option<Shot>,
    /// Heals and shields one use hands out in all, shots of a channel included.
    pub aid: f64,
    /// Whether any heal of it is a share of the damage it did.
    pub drains: bool,
    pub pick: Option<AllyPick>,
    pub on_hit: f64,
    pub resets_attack: bool,
    pub channel: Option<Channel>,
    pub waits: Waits,
    /// Set for what goes off by itself instead of being cast.
    pub trigger: Option<Trigger>,
    /// Share of the cooldown that bonus attack speed takes, per 100% of it, and the most.
    pub tempo: Option<(f64, f64)>,
}

/// What decides how much of a skill shot lands.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Shot {
    /// Seconds of warning whatever the distance, and more for each unit of it.
    pub delay: f64,
    pub per_unit: f64,
    /// Distance a target has to cover to be out of it.
    pub room: f64,
    /// Seconds of walking it takes from whom it hits, by its control and its slows.
    pub holds: f64,
}

#[derive(Clone, Debug)]
pub(crate) struct Trigger {
    pub event: Event,
    pub when: Vec<Condition>,
    /// Without a cooldown it goes off every time.
    pub uncapped: bool,
}

/// What a cast waits for before it goes off.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) enum Waits {
    /// An enemy within its reach.
    #[default]
    Foe,
    /// Either side in reach: raised stats pay off in attacking as much as in defending.
    Fight,
    /// Being under fire.
    Threat,
    /// Being under fire with someone short of cover.
    Wound,
    /// Having a control to lift; being controlled does not stop it.
    Controlled,
}

impl Cast {
    /// Multiplies all the damage of the ability by `by`.
    pub fn finish(&mut self, by: f64) {
        for bundle in self.payload.bundles_mut() {
            let wide = bundle.wide.iter_mut().flat_map(|w| &mut w.damage);
            for hit in bundle.damage.iter_mut().chain(wide) {
                hit.amount = hit.amount.scaled(by);
            }
        }
    }
}
