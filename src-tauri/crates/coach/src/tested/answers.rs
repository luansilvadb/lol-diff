//! Items that answer what the enemies have. How often each is made was counted over every team, and
//! against one that asks for them they are the common choice: there they have nothing to prove for
//! being rare. Told by what the item does and by what the five are, never by name.

use gamedata::gear::{Effect, GearStat, ItemSheet};
use gamedata::{Champion, DamageType};

use crate::book::Book;
use crate::known::Seat;

/// Abilities that heal among the five: an ordinary five have three.
const HEALS: f64 = 6.0;
/// Of the five dealing one kind of damage: an ordinary five have half of each.
const ONE_KIND: usize = 4;
/// As tough as the data rates anybody, and so many of those: one in six champions is.
const TOUGH: f64 = 3.0;
const TANKS: usize = 2;

/// What the enemies have that some item answers.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) struct Threats {
    healing: bool,
    magic: bool,
    physical: bool,
    tanks: bool,
}

impl Threats {
    /// Of the enemies that are named: nothing is asked for by those nobody knows.
    pub fn of(book: &Book, enemies: &[Seat]) -> Threats {
        let named = enemies.iter().filter_map(|seat| seat.champion.as_deref());
        let all: Vec<&Champion> = named.filter_map(|id| book.champion(id)).collect();
        let count = |is: &dyn Fn(&Champion) -> bool| all.iter().filter(|one| is(one)).count();
        let heals: f64 = all.iter().filter_map(|one| one.traits.get("heal")).sum();
        let deals = |kind: DamageType| count(&|one| one.damage_type == kind) >= ONE_KIND;
        let tough = |one: &Champion| one.ratings.get("toughness").is_some_and(|&t| t >= TOUGH);
        Threats {
            healing: heals >= HEALS,
            magic: deals(DamageType::Ap),
            physical: deals(DamageType::Ad),
            tanks: count(&tough) >= TANKS,
        }
    }

    pub fn answers(&self, item: &ItemSheet) -> bool {
        let gives = |stat: GearStat| item.stats.contains_key(&stat);
        let does = |is: fn(&Effect) -> bool| item.pieces.iter().flat_map(|p| &p.effects).any(is);
        let cuts_healing = || does(|effect| matches!(effect, Effect::Grievous { .. }));
        let gets_through = || {
            let shreds = does(|effect| matches!(effect, Effect::Shred(_)));
            gives(GearStat::ArmorPenPercent) || gives(GearStat::MagicPenPercent) || shreds
        };
        (self.healing && cuts_healing())
            || (self.magic && gives(GearStat::MagicResist))
            || (self.physical && gives(GearStat::Armor))
            || (self.tanks && gets_through())
    }
}
