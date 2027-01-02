use super::{Control, GivesBack, Growth, Packet, Slow, Tag};

/// Something a fighter casts: a champion ability or an item active.
#[derive(Clone, Debug, Default, PartialEq, PartialOrd)]
pub struct Ability {
    /// Seconds before ability haste. Fights follow one another, so a use that takes longer to come
    /// back than the time between two is ready at the start of only some of them.
    pub cooldown: f64,
    /// Uses that can be stored; 0 counts as 1.
    pub charges: u8,
    /// Seconds from one use to the next while several are stored, whatever the haste; 0 for none.
    pub charge_wait: f64,
    pub mana_cost: f64,
    /// Mana paid once, by the first use of the fight.
    pub mana_first: f64,
    /// How `mana_cost` grows from one use to the next.
    pub growth: Option<Growth>,
    pub cast_time: f64,
    pub channeled: Channeled,
    /// How much of `cast_time` it is only held for, walking and aiming: nobody sees it coming yet.
    pub held: f64,
    /// How much of `cast_time` it stands still, its aim set: it walks nowhere and is seen all along.
    pub rooted: f64,
    pub range: f64,
    /// Units per second; 0 for something that lands at once.
    pub projectile_speed: f64,
    pub shape: Shape,
    pub packets: Vec<Packet>,
    pub controls: Vec<Control>,
    pub slows: Vec<Slow>,
    /// Distance the caster closes on whom it wants to reach.
    pub dash: f64,
    /// The dash only goes to an enemy: it closes in and never helps to get away.
    pub dash_needs_enemy: bool,
    /// Share of on-hit effects applied to whom it hits.
    pub on_hit: f64,
    /// Share of the life steal that its physical damage applies, on-hit effects included.
    pub life_steal: f64,
    /// What it keeps of the damage taken after it, to give back.
    pub gives_back: Option<GivesBack>,
    /// The next basic attack comes at once.
    pub resets_attack: bool,
    /// The further casts of the same key.
    pub recast: Option<Recast>,
    /// Makes `packets` one shot of a stream that lasts after the cast.
    pub channel: Option<Channel>,
    /// A skill shot: whom it is aimed at may walk out of it. False always hits.
    pub aimed: bool,
    /// Its heals come from hitting an enemy: they are worth the share of a use that finds one.
    pub heals_on_hit: bool,
    /// Width of the line or radius of the area, in units; 0 when unknown.
    pub width: f64,
    /// Seconds from the end of the cast to all it does, damage included, during which whoever an
    /// area is over may leave (and an ally may be somewhere else); 0 lands at once.
    pub lands_after: f64,
    /// What it does gives less to whoever just got the same from someone else.
    pub shared: Option<Shared>,
    /// It only goes to enemies that carry this, and is kept while none in reach does. For what is
    /// aimed at enemies: help for the own side does not read it.
    pub needs: Option<Tag>,
    /// For what goes off by itself: those of one fighter with the same number share one cooldown,
    /// and any of them going off keeps them all waiting.
    pub waits_with: Option<u32>,
    /// For what goes off by itself: each enemy has a cooldown of its own. What one attacker splits
    /// among several still goes off once in all, however many blows or shots that takes; it takes
    /// an area, or the next one turned to after a fall, to get it on more.
    pub per_target: bool,
    /// Whether an enemy may cast a copy of it, or it is the cast of one.
    pub theft: Theft,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, PartialOrd)]
pub enum Theft {
    #[default]
    None,
    /// An ultimate, of which an enemy's `Hijack` may cast a copy.
    Takeable,
    /// Stands for a copy of an enemy's ultimate. Where that does not grow with ability power, each
    /// point of total or bonus attack damage it reads is this much of it.
    Hijack {
        per_attack_damage: f64,
        per_bonus_attack_damage: f64,
    },
}

/// How a cast that takes a while is held.
#[derive(Clone, Copy, Debug, Default, PartialEq, PartialOrd)]
pub struct Channeled {
    /// Seconds the caster is still at it once `cast_time` is over and what it does has begun.
    pub after: f64,
    /// The caster cannot walk until all of it is over.
    pub stands: bool,
    /// Whoever stuns, silences or knocks up the caster ends it, and what had yet to land is lost.
    pub breaks: bool,
    /// What it holds its target with, as a suppression, lasts only as long as the channel does.
    pub tethers: bool,
    /// The damage it does at once comes in one blow when it is over, or as soon as it is broken, in
    /// the share of it that had gone by. Not for one that comes out as a stream (`Channel`).
    pub at_end: bool,
}

/// Whoever got something of the same `group` in the last `seconds` gets only `share` of the next:
/// two allies who own the same item. It holds for all it does, on friends and on enemies.
#[derive(Clone, Copy, Debug, PartialEq, PartialOrd)]
pub struct Shared {
    pub group: u32,
    pub seconds: f64,
    pub share: f64,
}

/// `times` more casts follow each use, each one doing `packets`.
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct Recast {
    pub times: u8,
    pub packets: Vec<Packet>,
}

#[derive(Clone, Copy, Debug, PartialEq, PartialOrd)]
pub struct Channel {
    pub seconds: f64,
    pub per_second: f64,
    /// Share of on-hit effects each shot applies.
    pub on_hit: f64,
    pub replaces_attacks: bool,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, PartialOrd)]
pub enum Shape {
    #[default]
    Single,
    /// Hits about `targets` enemies when that many are close enough.
    Area { targets: f64 },
    /// Every enemy there is, wherever it stands and whether or not it is in the thick of the fight.
    Everyone,
    /// For what an event on an enemy sets off: not that one, but up to `targets` of those beside it.
    Beside { targets: f64 },
}
