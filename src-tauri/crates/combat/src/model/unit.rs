use super::cast::Cast;
use super::defense::Defense;
use super::modifier::{Mod, ModStat};
use super::offense::Offense;
use crate::input::{BoostStat, Stats};

/// A fighter as the simulation reads it. Built once, so that no step allocates.
#[derive(Clone, Debug)]
pub(crate) struct Unit {
    /// Sanitized attributes, allies' auras included.
    pub stats: Stats,
    pub start_health: f64,
    pub start_mana: f64,
    /// Distance the fighter tries to hold from whom it hits.
    pub stance: f64,
    /// Farthest it can hurt from, with attacks or abilities.
    pub reach: f64,
    /// 1 for who fights in the front line, 0 for who stands behind it.
    pub front: f64,
    /// Rough damage per second by type if left to work.
    pub threat: [f64; 3],
    /// Extra share of damage granted by allies.
    pub damage_share: f64,
    pub casts: Vec<Cast>,
    /// How many of them move it when it wants to.
    pub leaps: usize,
    pub offense: Offense,
    pub defense: Defense,
}

pub(crate) struct Built {
    pub units: Vec<Unit>,
    pub mods: Vec<Mod>,
    pub pools: Vec<Pool>,
}

/// The same change of an attribute, coming from more than one owner of what allies share.
#[derive(Clone, Debug)]
pub(crate) struct Pool {
    pub stat: BoostStat,
    group: u32,
    /// How much of what the others put counts beside the one that put the most.
    pub share: f64,
    /// Positions in `mods` and who puts them.
    pub members: Vec<(usize, usize)>,
}

impl Built {
    pub fn new(units: Vec<Unit>, mut mods: Vec<Mod>) -> Self {
        let mut pools: Vec<Pool> = Vec::new();
        for (id, modifier) in mods.iter().enumerate() {
            let (Some((shared, owner)), ModStat::Stat(stat)) = (modifier.shared, modifier.stat)
            else {
                continue;
            };
            let same = |pool: &&mut Pool| pool.stat == stat && pool.group == shared.group;
            match pools.iter_mut().find(same) {
                Some(pool) => pool.members.push((id, owner)),
                None => pools.push(Pool {
                    stat,
                    group: shared.group,
                    share: shared.share,
                    members: vec![(id, owner)],
                }),
            }
        }
        // With a single owner there is nothing to cut.
        pools.retain(|pool| pool.members.iter().any(|m| m.1 != pool.members[0].1));
        for (id, _) in pools.iter().flat_map(|pool| &pool.members) {
            mods[*id].pooled = true;
        }
        Self { units, mods, pools }
    }
}
