use super::cast::Cast;
use super::defense::Defense;
use super::modifier::{Mod, ModStat};
use super::offense::Offense;
use crate::input::{BoostStat, Event, Hitters, Stats, Tag};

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
    /// Share of the time it could attack in which it does.
    pub attacking: f64,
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
    /// Those of `mods` that are a tag, by position.
    pub tags: Vec<(usize, Tag)>,
    /// Whether anything makes the next hits on someone do less, and whether anything counts the
    /// hits of allies: what is only then kept track of.
    pub guarded: bool,
    pub shares_hits: bool,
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
    pub fn new(mut units: Vec<Unit>, mut mods: Vec<Mod>) -> Self {
        for cast in units.iter_mut().flat_map(|unit| &mut unit.casts) {
            cast.payload.sum_up();
        }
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
        let casts = || units.iter().flat_map(|unit| &unit.casts);
        let guarded = casts().any(|cast| cast.payload.guards());
        let shares_hits = casts().any(|cast| {
            let on = cast.trigger.as_ref().map(|trigger| trigger.event);
            matches!(on, Some(Event::Nth { by, .. }) if by != Hitters::Holder)
        });
        let tag = |(id, modifier): (usize, &Mod)| match modifier.stat {
            ModStat::Tag(tag) => Some((id, tag)),
            _ => None,
        };
        let tags = mods.iter().enumerate().filter_map(tag).collect();
        Self {
            units,
            mods,
            pools,
            tags,
            guarded,
            shares_hits,
        }
    }
}
