//! One ability of a sheet: its costs, its reach and what it does.

use serde::{Deserialize, Serialize};

use super::{Boost, Control, Depends, Formula, HealthCost, Help, Hit, Leap, State, Trigger, Whom};
use crate::gear::{Refund, Shred};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Slot {
    P,
    Q,
    W,
    E,
    R,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Ability {
    pub slot: Slot,
    /// The game's record, which mechanics and reports name.
    pub spell: String,
    /// The name of a second form's ability (a spider, a cannon); None for the default one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub form: Option<String>,
    pub ranks: u8,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub cooldown: Vec<f64>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub cost: Vec<f64>,
    pub resource: Resource,
    /// Health the champion gives for it, in place of `cost` or beside it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub health_cost: Option<HealthCost>,
    pub cast_time: f64,
    /// The same where attack speed makes it shorter; `cast_time` is then the longest it takes.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub quicker_cast: Option<Formula>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub charge: Option<Charge>,
    /// Set when the cast is a channel that keeps the champion in place or that a stun can end.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub channel: Option<Channel>,
    /// None when the ability has no reach of its own or covers the whole map.
    pub range: Option<f64>,
    pub missile_speed: Option<f64>,
    pub target: Target,
    /// Whether an enemy can walk out of it: a line, a cone or an area put on the ground. What is
    /// clicked on somebody, or happens around the champion, is not.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub aimed: bool,
    /// The whole width of the line, the radius of the area or the width of the cone halfway along.
    /// Of what helps several allies and harms nobody, how far around it does.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub width: Option<f64>,
    /// Seconds between the cast and what it does, to allies or enemies: an area that goes off later,
    /// something that flies for a set time. The flight at `missile_speed` is not in it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub lands_after: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub charges: Option<Charges>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub hits: Vec<Hit>,
    /// What some of its parts need besides landing. Whatever is only there sometimes and is not
    /// named here counts for nothing in an ordinary fight.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub depends: Vec<Depends>,
    /// Who gets the heals, shields and states that are not for the champion alone.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub helps: Vec<Help>,
    /// Each use either gives its heals and shields or harms an enemy, never both.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub either: bool,
    /// What its uses have counted toward something is kept however long ago they were.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub banks: bool,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub controls: Vec<Control>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub dash: Option<Leap>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub boosts: Vec<Boost>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub states: Vec<State>,
    /// Where the charges held grow with the rank; `charges.max` is the most of them.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub charges_by_rank: Vec<u8>,
    /// The same unit cannot be affected again for this long, per rank.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub target_cooldown: Vec<f64>,
    /// Set when bonus attack speed also shortens the cooldown.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cooldown_by_attack_speed: Option<CooldownByAttackSpeed>,
    /// The next attacks the ability changes: what waits for an attack lasts that many of them.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub empowered: Option<Empowered>,
    /// Armor and magic resist the target loses.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub shreds: Vec<Shred>,
    /// Cooldown given back, and what does it.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub refunds: Vec<CooldownRefund>,
    /// A takedown gives it back only when the ability itself makes it.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub own_blow: bool,
    /// What the passive counts is all there when the champion comes into the game and whenever it is
    /// left: only a use spends it.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub comes_counted: bool,
    /// What could not be worked out. Nothing is left as a silent zero.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub unresolved: Vec<Unresolved>,
}

impl Ability {
    /// Who gets the heal or shield read from `what`, or the state of that name.
    pub fn whom(&self, what: &str) -> Whom {
        self.helps.iter().find(|help| help.what == what).map_or(Whom::Caster, |help| help.whom)
    }

    /// How far around the champion what goes by that name gets, when not as far as the ability.
    pub fn within(&self, what: &str) -> Option<f64> {
        self.helps.iter().find(|help| help.what == what)?.within
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum Resource {
    #[default]
    None,
    Mana,
    Energy,
    Health,
    Other,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum Target {
    #[default]
    Single,
    Area,
    Line,
    Cone,
    SelfCast,
    Ally,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Charges {
    pub max: u8,
    pub recharge: Vec<f64>,
}

/// The cooldown loses `per_bonus` of itself for each 100% of bonus attack speed, `at_most` at most.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct CooldownByAttackSpeed {
    pub per_bonus: f64,
    pub at_most: f64,
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Empowered {
    pub attacks: u8,
    /// How long the champion has to use them; None where the game says nothing.
    pub seconds: Option<f64>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct CooldownRefund {
    pub on: Trigger,
    /// `what` is `Itself` for the ability's own cooldown; `share` is of the time left.
    pub refund: Refund,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Unresolved {
    pub what: String,
    pub why: String,
}

/// Held and let go: beyond the cast time, the `AtBest` hits replace the ordinary ones bit by bit.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Charge {
    /// Until it is at its most.
    pub seconds: f64,
    /// The champion walks and aims meanwhile.
    pub walks: bool,
    /// How far it reaches held all the way, where that grows, and how far it dashes if it does.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reach: Option<f64>,
    /// Held all the way, what it sets off on its target hits that much harder.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub amplifies: Option<f64>,
}

/// What the champion keeps doing for as long as the cast takes.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Channel {
    pub walks: bool,
    /// A stun, a silence or being thrown puts an end to it.
    pub breaks: bool,
    /// Seconds it goes on for past the cast time, what it does having begun already.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub after: Option<f64>,
}
