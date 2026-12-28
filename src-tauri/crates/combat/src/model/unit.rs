use super::cast::Cast;
use super::defense::Defense;
use super::modifier::{Mod, ModStat};
use super::offense::Offense;
use super::slots::Slots;
use crate::input::{BoostStat, Event, Hitters, StateKind, Stats, Tag};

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
    /// While it is shrouded, how near an enemy has to be to touch it.
    pub shroud: f64,
    /// Rough damage per second by type if left to work.
    pub threat: [f64; 3],
    /// Extra share of damage granted by allies.
    pub damage_share: f64,
    /// Those with a key first.
    pub casts: Vec<Cast>,
    pub keyed: usize,
    pub lingering: Lingering,
    /// How many of them move it when it wants to.
    pub leaps: usize,
    pub offense: Offense,
    pub defense: Defense,
}

/// The casts that go on doing something after they were used.
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct Lingering {
    /// Over time, or by slowing down whom the rest of the same shot is aimed at.
    pub ticking: Slots,
    pub channels: Slots,
    /// Channels that whoever stuns or silences their caster ends.
    pub breaks: Slots,
    /// On the attacks that come after.
    pub attacks: Slots,
    /// Keeping the damage taken, to give it back.
    pub keeping: Slots,
}

impl Lingering {
    fn of(casts: &[Cast]) -> Self {
        let those = |does: fn(&Cast) -> bool| {
            let all = casts.iter().enumerate();
            all.filter(|(_, cast)| does(cast)).map(|(c, _)| c).collect()
        };
        Self {
            ticking: those(|cast| cast.shot.is_some() || cast.payload.over_seconds > 0.0),
            channels: those(|cast| cast.channel.is_some()),
            breaks: those(|cast| cast.breaks),
            attacks: those(|cast| {
                cast.payload.next.has.anything || cast.payload.lasting.has.anything
            }),
            keeping: those(|cast| cast.gives_back.is_some()),
        }
    }
}

pub(crate) struct Built {
    pub units: Vec<Unit>,
    pub mods: Vec<Mod>,
    pub pools: Vec<Pool>,
    /// Those of `mods` that are a tag, by position.
    pub tags: Vec<(usize, Tag)>,
    /// Whether anything makes the next hits on someone do less, anything counts the hits of allies,
    /// and anyone ever has a spell shield: what is only then kept track of.
    pub guarded: bool,
    pub shares_hits: bool,
    pub veiled: bool,
    /// Whether anyone can be out of the reach of some enemies and not of others.
    pub secludes: bool,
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
        for unit in &mut units {
            unit.casts.iter_mut().for_each(|cast| cast.payload.sum_up());
            unit.lingering = Lingering::of(&unit.casts);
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
        let veils = |(kind, _): &(StateKind, f64)| *kind == StateKind::SpellShield;
        let veiled = units.iter().any(|unit| unit.defense.spell_shield > 0.0)
            || casts().any(|cast| {
                let mut all = cast.payload.friendly();
                all.any(|parcel| parcel.states.iter().any(veils))
            });
        let isolates = |cast: &Cast| {
            let mut foes = cast
                .payload
                .bundles()
                .into_iter()
                .filter_map(|b| b.foe.as_ref());
            foes.any(|parcel| parcel.isolates > 0.0)
        };
        let secludes = units.iter().any(|unit| unit.shroud > 0.0) || casts().any(isolates);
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
            veiled,
            secludes,
        }
    }
}
