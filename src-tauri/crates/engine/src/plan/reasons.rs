//! Why an item, in words: the numbers of `why` that stand out.

use coach::Why;
use gamedata::DamageType;

use super::book::Book;
use super::question::ItemQuestion;
use crate::attributes::{ChampionNumbers, ItemNumbers};
use crate::{Db, TextKey};

/// An enemy is named when the item would be worth this much less without them.
const AGAINST: f64 = 0.15;
/// A kind of fight is named when this much of the item goes there, and this much more than of the
/// others.
const PLENTY: f64 = 0.35;
const LEANS: f64 = 0.1;
/// An effect is named when this much of the item is lost with it.
const DOES_IT: f64 = 0.35;
/// Reasons of the usual kind speak of the enemy team as a whole.
const MOST: f64 = 0.6;
/// Nobody reads more under an item.
pub(super) const SHOWN: usize = 2;
/// By `Why::scenes`.
const SCENES: [&str; 3] = ["build.why.lane", "build.why.encounter", "build.why.team"];

const DAMAGE: [&str; 9] = ["ad", "ap", "as", "crit", "lethality", "armorPen", "magicPen", "magicPenFlat", "onHit"];

/// Whether an item is there to last, and not to kill.
pub(super) fn holds(db: &Db, id: u32) -> bool {
    let gives = |stats: &[&str]| db.item(id).is_some_and(|item| stats.iter().any(|stat| item.gives(stat)));
    gives(&["hp", "armor", "mr"]) && !gives(&DAMAGE)
}

/// The enemies as a whole.
pub(super) struct Team<'a> {
    db: &'a Db,
    physical: f64,
    heals: bool,
}

impl<'a> Team<'a> {
    pub fn of(db: &'a Db, question: &ItemQuestion) -> Self {
        let known = question.enemies.iter().filter_map(|seat| db.champion(seat.champion.as_deref()?));
        let (mut all, mut physical, mut heals) = (0.0, 0.0, false);
        for enemy in known {
            all += 1.0;
            physical += if enemy.damage_type == DamageType::Ad { 1.0 } else { 0.0 };
            heals |= enemy.ability_trait("heal") >= 2.0;
        }
        Team { db, physical: if all > 0.0 { physical / all } else { 0.5 }, heals }
    }

    // What only a look at the whole team explains.
    fn whole(&self, id: u32) -> Option<&'static str> {
        let item = self.db.item(id)?;
        let (armor, mr) = (item.gives("armor"), item.gives("mr"));
        match () {
            () if item.flag("grievous") && self.heals => Some("build.grievous"),
            () if armor && !mr && self.physical >= MOST => Some("build.armor"),
            () if mr && !armor && self.physical <= 1.0 - MOST => Some("build.mr"),
            () => None,
        }
    }
}

fn shares(why: &Why) -> [f64; 3] {
    why.scenes.map(|gain| if why.gain > 0.0 { gain / why.gain } else { 0.0 })
}

/// How much of an ordinary item of these goes to each kind of fight. Alone, an item always works
/// where fights are most frequent, which says nothing of it.
pub(super) fn leaning(all: &[Why]) -> [f64; 3] {
    let mut sum = [0.0; 3];
    for why in all {
        for (sum, share) in sum.iter_mut().zip(shares(why)) {
            *sum += share / all.len() as f64;
        }
    }
    sum
}

pub(super) fn reasons(team: &Team, book: &Book, leaning: &[f64; 3], why: &Why) -> Vec<TextKey> {
    if why.gain <= 0.0 {
        return Vec::new();
    }
    let much = |lost: f64, least: f64| lost / why.gain >= least;
    let enemy = why.enemies.first().filter(|(_, lost)| much(*lost, AGAINST)).map(|(enemy, _)| {
        let key = if holds(team.db, why.item) { "build.why.holds" } else { "build.why.against" };
        TextKey::with(key, [("enemy", enemy.as_str().into())])
    });
    let scenes = SCENES.into_iter().zip(shares(why)).zip(leaning).filter(|((_, share), _)| *share >= PLENTY);
    let more = scenes.map(|((key, share), usual)| (key, share - usual)).filter(|(_, more)| *more >= LEANS);
    let scene = more.max_by(|(_, one), (_, other)| one.total_cmp(other));
    let effect = why.effects.first().filter(|(_, lost)| much(*lost, DOES_IT)).map(|(name, _)| {
        match book.place_of(why.item, name) {
            Some(place) => {
                TextKey::with("build.why.effectNamed", [("effect", f64::from(why.item).into()), ("place", (place as f64).into())])
            }
            None => TextKey::new("build.why.effect"),
        }
    });
    let whole = team.whole(why.item).map(TextKey::new);
    let all = enemy.into_iter().chain(scene.map(|(key, _)| TextKey::new(key))).chain(whole.or(effect));
    all.take(SHOWN).collect()
}
