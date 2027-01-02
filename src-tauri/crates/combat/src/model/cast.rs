use super::payload::{Payload, Reach};
use crate::input::{AllyPick, Channel, Condition, Event, GivesBack, Growth, Shared, Tag};
use crate::outcome::Source;
use crate::sim::constants::WINDOW;

/// An ability ready to run.
#[derive(Clone, Debug, Default)]
pub(crate) struct Cast {
    /// The ability or effect it is credited to.
    pub by: Source,
    /// Uses regained per second.
    pub recharge: f64,
    pub stored: f64,
    /// Seconds from one stored use to the next, 0 for none.
    pub wait: f64,
    pub mana_cost: f64,
    pub mana_first: f64,
    pub growth: Option<Growth>,
    pub cast_time: f64,
    /// The part of `cast_time` before a channel starts to do its thing, and its cooldown to run.
    pub wind_up: f64,
    /// Seconds until it is over, whether its caster cannot walk meanwhile, and whether whoever stuns
    /// or silences it ends it.
    pub lasts: f64,
    pub stands: bool,
    pub breaks: bool,
    /// Whether what it holds enemies with ends when its channel does.
    pub tethers: bool,
    /// Whether its damage comes in one blow when it is all over.
    pub at_end: bool,
    /// Whether something flies at whom it is for, which a wall stops.
    pub flies: bool,
    /// Seconds of it during which its caster stands still for its charge.
    pub rooted: f64,
    /// Farthest a target can be, dash included.
    pub range: f64,
    pub dash: f64,
    /// Whether the dash can only go to an enemy.
    pub to_foe: bool,
    /// Distance it moves the caster away.
    pub retreat: f64,
    /// Enemies hit at once.
    pub area: f64,
    /// It gets to each of them, wherever they stand.
    pub everyone: bool,
    /// Enemies it lands on beside the one its event did, in place of that one; 0 for that one.
    pub beside: f64,
    /// In how many of the fights its caster finds it worth stopping for, 0..=1.
    pub worth: f64,
    /// Casts that one use counts as (its recasts included).
    pub casts: f64,
    /// Apart, as it is large and every step goes through all of them to use a few.
    pub payload: Box<Payload>,
    /// Set for what can be walked out of.
    pub shot: Option<Shot>,
    /// Heals and shields one use hands out in all, shots of a channel included.
    pub aid: f64,
    /// Whether any heal of it is a share of the damage it did.
    pub drains: bool,
    pub heals_on_hit: bool,
    pub pick: Option<Allies>,
    /// Share of on-hit effects it applies, and where when not on whom it is aimed at.
    pub on_hit: f64,
    pub on_hit_at: Option<Reach>,
    /// Seconds between the use and what it does.
    pub lands_after: f64,
    /// The group its harm is shared with.
    pub shared: Option<Shared>,
    pub resets_attack: bool,
    /// Share of the life steal its physical damage applies.
    pub life_steal: f64,
    pub gives_back: Option<GivesBack>,
    /// It takes health of its caster by the second: damage taken, which it keeps like any other.
    pub drains_itself: bool,
    pub channel: Option<Channel>,
    pub waits: Waits,
    /// Set for what goes off by itself instead of being cast.
    pub trigger: Option<Trigger>,
    /// Share of the cooldown that bonus attack speed takes, per 100% of it, and the most.
    pub tempo: Option<(f64, f64)>,
    /// What an enemy has to carry for it to go to that enemy.
    pub needs: Option<Tag>,
    /// What it sets off only on whoever carries this, whom it would rather go to.
    pub seeks: Option<Tag>,
}

/// Which allies the friendly part goes to.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Allies {
    pub pick: AllyPick,
    /// Set when only those close enough get it.
    pub zone: Option<Zone>,
    /// Whether nothing of it is used with nobody there to take it: then all that is used is theirs.
    pub sure: bool,
}

/// An area that helps the allies in it.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Zone {
    pub radius: f64,
    /// How far from the caster it can be put down; `None` for one around the caster.
    pub range: Option<f64>,
    pub delay: f64,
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
    /// The slot whose cooldown it waits for: its own, or that of the first it shares one with.
    pub clock: usize,
    /// Each enemy keeps a cooldown of its own.
    pub per_target: bool,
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
    /// How much of each enemy past the first is there to be hit, `usual` being that of an area.
    #[inline]
    pub fn crowd(&self, usual: f64) -> f64 {
        if self.everyone {
            1.0
        } else {
            usual
        }
    }

    /// Nobody stands still in the middle of a fight for a heal or a shield worth less than what it
    /// would do meanwhile, `hurts` being its damage per second. Only for what takes longer than any
    /// other cast, and by how much it is worth, since nobody weighs it that finely.
    pub fn weigh(&mut self, hurts: f64) {
        if self.waits == Waits::Wound && self.trigger.is_none() && self.cast_time > WINDOW {
            let lost = hurts * self.cast_time;
            let (aid, lost) = (self.aid * self.aid, lost * lost);
            self.worth = if aid > 0.0 { aid / (aid + lost) } else { 0.0 };
        }
    }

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
