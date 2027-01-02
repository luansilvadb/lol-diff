//! What the five enemies are, each side of it told as how far it is from an ordinary five. Whoever
//! is not known yet counts as ordinary.

use gamedata::{gold_worth, Champion, DamageType, Item};

use super::question::{Match, Seat};
use crate::attributes::{ChampionNumbers, ItemNumbers};
use crate::live::stat_at;
use crate::Db;

/// The lane opponent counts twice: it is who the first items are bought against.
const RIVAL: f64 = 2.0;
const SEATS: f64 = 6.0;
/// How much the match counts next to what people do. At 1 a build leaves the usual one about as
/// often as people do; at 2, twice as often, and it wins no less.
const MATCH: f64 = 2.0;
/// Gold of items under which a team says nothing yet of what it buys.
const TELLING_GOLD: f64 = 3000.0;
/// The level enemies usually are at once I hold this many finished items.
const LEVELS: [f64; 5] = [4.0, 8.0, 11.0, 13.0, 15.0];

const PHYSICAL: [&str; 5] = ["ad", "lethality", "crit", "as", "armorPen"];
const MAGIC: [&str; 3] = ["ap", "magicPen", "magicPenFlat"];

/// One number for each thing the rules look at.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(super) struct Foes {
    /// Shares of the five: who deal magic damage, who are tough, and so on.
    pub magic: f64,
    pub tough: f64,
    pub healers: f64,
    pub assassins: f64,
    pub control: f64,
    pub marksmen: f64,
    pub shielders: f64,
    pub armor: f64,
    pub resist: f64,
    pub health: f64,
    /// Shares of the gold their items took.
    pub physical_gold: f64,
    pub magic_gold: f64,
    pub crit: f64,
}

/// The same numbers of an ordinary five, over 600 thousand purchases of real matches.
const ORDINARY: Foes = Foes {
    magic: 0.464,
    tough: 0.146,
    healers: 0.100,
    assassins: 0.294,
    control: 0.542,
    marksmen: 0.225,
    shielders: 0.068,
    armor: 0.596,
    resist: 0.435,
    health: 0.453,
    physical_gold: 0.577,
    magic_gold: 0.312,
    crit: 0.051,
};

impl Foes {
    fn zip(self, other: Foes, with: impl Fn(f64, f64) -> f64) -> Foes {
        Foes {
            magic: with(self.magic, other.magic),
            tough: with(self.tough, other.tough),
            healers: with(self.healers, other.healers),
            assassins: with(self.assassins, other.assassins),
            control: with(self.control, other.control),
            marksmen: with(self.marksmen, other.marksmen),
            shielders: with(self.shielders, other.shielders),
            armor: with(self.armor, other.armor),
            resist: with(self.resist, other.resist),
            health: with(self.health, other.health),
            physical_gold: with(self.physical_gold, other.physical_gold),
            magic_gold: with(self.magic_gold, other.magic_gold),
            crit: with(self.crit, other.crit),
        }
    }
}

/// What a champion is, in the words of the rules.
pub(super) fn is_tough(champion: &Champion) -> bool {
    champion.ratings.get("toughness").is_some_and(|score| *score >= 3.0)
}

pub(super) fn is_healer(champion: &Champion) -> bool {
    champion.ability_trait("heal") >= 2.0
}

pub(super) fn is_shielder(champion: &Champion) -> bool {
    champion.ability_trait("shield") >= 2.0
}

pub(super) fn has_tag(champion: &Champion, tag: &str) -> bool {
    champion.tags.iter().any(|own| own == tag)
}

fn one(holds: bool) -> f64 {
    f64::from(u8::from(holds))
}

fn worth(items: &[&Item], stats: &[&str]) -> f64 {
    let given = |item: &&Item| stats.iter().map(|stat| item.given(stat) * gold_worth(stat)).sum::<f64>();
    items.iter().map(given).sum()
}

fn foe(champion: &Champion, items: &[&Item], level: f64) -> Foes {
    let sum = |stat: &str| items.iter().map(|item| item.given(stat)).sum::<f64>();
    let has = |base: &str, growth: &str, stat: &str| {
        let own = stat_at(champion.base_stat(base), champion.base_stat(growth), level);
        if own.is_finite() { own + sum(stat) } else { sum(stat) }
    };
    Foes {
        magic: one(champion.damage_type == DamageType::Ap),
        tough: one(is_tough(champion)),
        healers: one(is_healer(champion)),
        assassins: one(has_tag(champion, "Assassin")),
        control: champion.ability_trait("hardCC").max(0.0) / 2.0,
        marksmen: one(has_tag(champion, "Marksman")),
        shielders: one(is_shielder(champion)),
        armor: has("armor", "armorperlevel", "armor") / 100.0,
        resist: has("spellblock", "spellblockperlevel", "mr") / 100.0,
        health: has("hp", "hpperlevel", "hp") / 3000.0,
        crit: sum("crit") / 50.0,
        ..Foes::default()
    }
}

/// Everything the rules go by.
pub(super) struct Scene {
    /// How far the five are from an ordinary five, `MATCH` times.
    pub foes: Foes,
    /// My damage is physical: 1, or 0 for magic.
    pub physical: f64,
    /// 1 for the least tough champions, 0 for the toughest.
    pub frail: f64,
    /// An ally already cuts healing.
    pub healing_cut: bool,
}

// Only what is finished: a build that followed every part somebody buys would never settle.
fn finished<'a>(db: &'a Db, seat: &Seat) -> Vec<&'a Item> {
    let items = seat.items.iter().filter_map(|id| db.held(*id));
    items.filter(|item| matches!(item.category.as_str(), "legendary" | "epic" | "boots" | "boots-upgrade")).collect()
}

impl Scene {
    /// `mine`: how many finished items I hold by then.
    pub fn of(db: &Db, game: &Match, mine: usize) -> Scene {
        let level = LEVELS[mine.min(LEVELS.len() - 1)];
        let rival = game.rival().map(|rival| &rival.champion);
        let (mut sum, mut seats, mut physical, mut magic) = (Foes::default(), 0.0, 0.0, 0.0);
        for enemy in &game.enemies {
            let Some(champion) = db.champion(&enemy.champion) else { continue };
            let items = finished(db, enemy);
            let weight = if rival == Some(&enemy.champion) { RIVAL } else { 1.0 };
            sum = sum.zip(foe(champion, &items, level), |sum, own| sum + weight * own);
            seats += weight;
            physical += worth(&items, &PHYSICAL);
            magic += worth(&items, &MAGIC);
        }
        let unknown = (SEATS - seats).max(0.0);
        let mut foes = sum.zip(ORDINARY, |sum, usual| (sum + unknown * usual) / (seats + unknown));
        let untold = (TELLING_GOLD - physical - magic).max(0.0);
        let gold = |own: f64, usual: f64| (own + untold * usual) / (physical + magic + untold);
        foes.physical_gold = gold(physical, ORDINARY.physical_gold);
        foes.magic_gold = gold(magic, ORDINARY.magic_gold);
        let me = db.champion(&game.me.champion);
        let toughness = me.and_then(|me| me.ratings.get("toughness")).copied().unwrap_or(1.0);
        Scene {
            foes: foes.zip(ORDINARY, |own, usual| MATCH * (own - usual)),
            physical: one(me.is_none_or(|me| me.damage_type == DamageType::Ad)),
            frail: 1.0 - (toughness - 1.0) / 2.0,
            healing_cut: game.allies.iter().flat_map(|ally| finished(db, ally)).any(|item| item.flag("grievous")),
        }
    }
}
