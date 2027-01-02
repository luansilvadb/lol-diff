//! What a pick is worth in a draft by what came of matches already played: how it does with each ally
//! and against each enemy (`crosses`), whom it meets in its lane, and a team that deals one type of
//! damage. How strong a champion is overall is left out on purpose: that is the meta, which grows old
//! in weeks and every other site tells.

use gamedata::{Counted, DamageType, LaneMatchups, Matchups};

use crate::crosses::Stand;
use crate::Db;

/// Somebody already picked.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Taken {
    pub champion: String,
    pub lane: Option<String>,
}

/// A draft as my side sees it, without me.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Draft {
    pub lane: String,
    pub allies: Vec<Taken>,
    pub enemies: Vec<Taken>,
    /// The enemy of my lane, when it is known.
    pub facing: Option<String>,
    pub banned: Vec<String>,
}

/// Two lane opponents, as one of them sees it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Meeting {
    pub matches: u32,
    /// Gold at 14 minutes beyond what both usually have.
    pub gold: f64,
    pub margin: f64,
}

impl Meeting {
    /// More than chance alone would give.
    pub fn is_proven(&self) -> bool {
        self.gold.abs() > self.margin
    }
}

/// What a pick wins in 100 matches more than the usual one of the lane, and from whom.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Note {
    /// Each enemy and each ally something is known of.
    pub against: Vec<(String, f64)>,
    pub beside: Vec<(String, f64)>,
    /// With it the team deals only this type of damage.
    pub one_type: Option<(DamageType, f64)>,
}

impl Note {
    pub fn wins(&self) -> f64 {
        let met = self.against.iter().chain(&self.beside).map(|(_, wins)| wins);
        met.sum::<f64>() + self.one_type.map_or(0.0, |(_, wins)| wins)
    }
}

/// Lanes whose damage tells. What the support deals changes nothing in real matches.
const DEALERS: [&str; 4] = ["TOP", "JUNGLE", "MIDDLE", "BOTTOM"];

pub fn meeting(lane: &LaneMatchups, me: &str, other: &str) -> Option<Meeting> {
    let (first, second) = if me < other { (me, other) } else { (other, me) };
    let (matches, gold, margin) = *lane.met.get(first)?.get(second)?;
    let side = if first == me { 1.0 } else { -1.0 };
    Some(Meeting { matches, gold: side * f64::from(gold), margin: f64::from(margin) })
}

impl Draft {
    /// Nobody can pick a champion twice, nor one that is banned.
    pub fn is_free(&self, champion: &str) -> bool {
        let taken = self.allies.iter().chain(&self.enemies).map(|one| &one.champion).chain(&self.banned);
        !taken.into_iter().any(|one| one.eq_ignore_ascii_case(champion))
    }

    /// The one type the rest of the team deals, once all of them are known.
    fn dealt(&self, db: &Db) -> Option<DamageType> {
        if !DEALERS.contains(&self.lane.as_str()) {
            return None;
        }
        let in_lane = |lane: &&str| self.allies.iter().find(|ally| ally.lane.as_deref() == Some(*lane));
        let others = DEALERS.iter().filter(|lane| **lane != self.lane);
        let types: Option<Vec<DamageType>> = others.map(|lane| db.damage(&in_lane(lane)?.champion)).collect();
        let types = types?;
        types.iter().all(|one| *one == types[0]).then(|| types[0])
    }

    pub fn note(&self, db: &Db, table: &Matchups, champion: &str) -> Note {
        let stand = |id: &str, lane: Option<&str>| Stand::of(&table.crosses, db.champion(id)?, lane);
        let me = stand(champion, Some(&self.lane));
        let in_lane = |enemy: &Taken| {
            let lane = table.lanes.get(&self.lane).filter(|_| self.facing.as_ref() == Some(&enemy.champion))?;
            let [worth, _] = lane.worth?;
            Some(worth * meeting(lane, champion, &enemy.champion)?.gold / 100.0)
        };
        let against = |enemy: &Taken| {
            let crossed = me.as_ref().zip(stand(&enemy.champion, enemy.lane.as_deref())).map(|(me, other)| me.against(&other));
            let wins = crossed.into_iter().chain(in_lane(enemy)).reduce(|a, b| a + b)?;
            Some((enemy.champion.clone(), wins))
        };
        let beside = |ally: &Taken| {
            let wins = me.as_ref()?.beside(&stand(&ally.champion, ally.lane.as_deref())?);
            Some((ally.champion.clone(), wins))
        };
        let one_type = || {
            let dealt = self.dealt(db).filter(|dealt| db.damage(champion) == Some(*dealt))?;
            let [wins, margin]: Counted = match dealt {
                DamageType::Ad => table.physical,
                DamageType::Ap => table.magic,
            };
            (wins.abs() > margin).then_some((dealt, wins))
        };
        Note {
            against: self.enemies.iter().filter_map(against).collect(),
            beside: self.allies.iter().filter_map(beside).collect(),
            one_type: one_type(),
        }
    }
}
