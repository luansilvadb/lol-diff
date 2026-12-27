//! What an ability is aimed at.

use gamedata::kit::{Ability, Hit, HitKind, Mechanic, Slot, Target, Timing, Trigger, Whom};
use lazy_regex::regex;

use super::{flight, given, numbers, skillshot};
use crate::game::{Records, Spell};

pub fn target(spell: Spell, text: &str, hits_enemies: bool) -> Target {
    let text = text.to_lowercase();
    if !hits_enemies && regex!(r"\b(?:ally|allied)\b").is_match(&text) {
        return Target::Ally;
    }
    if skillshot::opens_around(spell) {
        return Target::Area;
    }
    let line = spell.number("mLineWidth").is_some_and(|w| w > 0.0);
    match spell.targeting() {
        Some("Self") => Target::SelfCast,
        Some("SelfAoe" | "Area" | "AreaClamped" | "TerrainLocation") => Target::Area,
        Some("Cone") => Target::Cone,
        Some("Direction" | "DragDirection") => Target::Line,
        Some("Location" | "LocationClamped" | "TargetOrLocation" | "WallDetection") => {
            if line {
                Target::Line
            } else {
                Target::Area
            }
        }
        _ => Target::Single,
    }
}

/// Where a spell reaches, how fast it flies, what it is aimed at and whether that can be dodged.
#[derive(Clone, Copy, Debug)]
pub struct Aim {
    pub range: Option<f64>,
    pub missile_speed: Option<f64>,
    pub target: Target,
    pub aimed: bool,
    pub width: Option<f64>,
}

impl Aim {
    /// `target` is what the words and the record's own targeting make of it.
    pub fn new(family: &[Spell], spell: Spell, target: Target) -> Self {
        let (range, aimed) = (flight::range(family), skillshot::pointed(spell));
        let target = if aimed { skillshot::shape(family, target) } else { target };
        Self {
            range,
            missile_speed: flight::missile_speed(family, range),
            target,
            aimed,
            width: skillshot::width(family, target, range),
        }
    }

    /// The same for a spell known to hurt, from its records alone.
    pub fn of(records: &Records, spell: Spell) -> Self {
        Self::new(&records.family(spell), spell, target(spell, "", true))
    }

    pub fn put(self, on: &mut Ability) {
        (on.range, on.missile_speed, on.target) = (self.range, self.missile_speed, self.target);
        (on.aimed, on.width) = (self.aimed, self.width);
    }
}

/// Whether it does something to the enemy it reaches, and not only through later attacks.
fn harms(ability: &Ability, mechanics: &[Mechanic]) -> bool {
    let lands = |hit: &Hit| {
        !matches!(hit.kind, HitKind::Heal | HitKind::Shield)
            && !matches!(hit.timing, Timing::NextAttack | Timing::PerAttack)
    };
    let its =
        |on: &[Trigger]| on.iter().any(|on| [Trigger::Cast(ability.slot), Trigger::Hit(ability.slot)].contains(on));
    let released = |mechanic: &Mechanic| match mechanic {
        // The orb of Ezreal's W deals nothing until something sets it off, and misses all the same.
        Mechanic::Mark { applied, .. } => its(applied),
        Mechanic::Stored { release, .. } => *release == Some(ability.slot),
        Mechanic::Echo { slot, .. } | Mechanic::EnemyStasis { slot, .. } | Mechanic::Later { slot, .. } => {
            *slot == ability.slot
        }
        _ => false,
    };
    ability.hits.iter().any(lands)
        || !ability.controls.is_empty()
        || !ability.shreds.is_empty()
        || mechanics.iter().any(released)
}

/// Once the whole sheet is known: whom its bonuses are for, what goes off with each attack, and that
/// what harms nobody is not dodged. The width left is then how far around it helps allies.
pub fn settle(records: &Records, abilities: &mut [Ability], mechanics: &[Mechanic]) {
    for ability in abilities {
        given::settle(ability);
        for hit in &mut ability.hits {
            hit.on_attack &= hit.timing == Timing::PerAttack;
        }
        let homing = || records.named(&ability.spell).is_some_and(|s| skillshot::throws_homing(&records.family(s)));
        let finds_its_way = ability.dash.is_some() && homing();
        let harms = harms(ability, mechanics);
        ability.aimed &= harms && !finds_its_way;
        // What only changes the champion reaches nowhere.
        if ability.range.is_none() && ability.slot != Slot::P && (harms || given::to_friends(ability).next().is_some())
        {
            ability.range = records.named(&ability.spell).and_then(numbers::unsaid_range);
        }
        if !ability.aimed {
            // A wall stands for whoever is behind it, however far.
            let several = given::to_friends(ability)
                .any(|help| help.what != "Screen" && matches!(help.whom, Whom::Team | Whom::OtherAllies));
            let spell = records.named(&ability.spell).filter(|_| several);
            ability.width = spell.and_then(|spell| skillshot::helped_within(&records.family(spell), ability.target));
        }
    }
}
