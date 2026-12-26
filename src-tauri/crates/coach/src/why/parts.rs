//! An item taken apart: the same fights without it, without one of its effects, and without one
//! of the enemies.

use advisor::{paired, Scene};

use super::look::Look;
use super::versions::{versions, Me, BARE, EFFECTS, NUMBERS, WHOLE};
use super::ByScene;
use crate::judge::{Fight, MatchJudge};
use crate::parallel;

pub(super) struct Parts {
    pub scenes: [f64; 3],
    pub by_scene: ByScene,
    pub calls: usize,
}

/// An item ready to be taken apart.
struct Taken<'l, 'b> {
    look: &'l Look<'b>,
    names: Vec<&'b str>,
    versions: Vec<Me>,
    fights: Vec<(Scene, &'l Fight)>,
    /// The same without one of the known enemies, by the place of that one.
    fewer: Vec<(usize, Scene, Fight)>,
}

fn most_first(mut list: Vec<(String, [f64; 3])>) -> Vec<(String, [f64; 3])> {
    let whole = |by_scene: &[f64; 3]| by_scene.iter().sum::<f64>();
    list.sort_by(|(a, one), (b, other)| {
        let by_worth = whole(other).total_cmp(&whole(one));
        by_worth.then_with(|| a.cmp(b))
    });
    list
}

impl<'l, 'b> Taken<'l, 'b> {
    fn new(judge: &'l MatchJudge<'b>, look: &'l Look<'b>) -> Taken<'l, 'b> {
        let (names, versions) = versions(judge, look);
        let fights = look.fights();
        // An enemy who was all there was takes the fight away, and what the item did in it.
        let named = judge.party.named.iter().enumerate();
        let fewer = fights.iter().flat_map(|&(scene, fight)| {
            let gone = named.clone();
            gone.filter_map(move |(enemy, &at)| Some((enemy, scene, fight.less(at)?)))
        });
        Taken {
            look,
            names,
            versions,
            fewer: fewer.collect(),
            fights,
        }
    }

    /// Every version in every fight, and then only those with and without it in the smaller ones.
    fn bouts(&self) -> Vec<(&Fight, &Me)> {
        let every = self.fights.iter().flat_map(|&(_, fight)| {
            let all = self.versions.iter();
            all.map(move |me| (fight, me))
        });
        let smaller = self.fewer.iter().flat_map(|(_, _, fight)| {
            let two = self.versions.iter().take(EFFECTS - 1);
            two.map(move |me| (fight, me))
        });
        every.chain(smaller).collect()
    }

    /// `margins` are those of `bouts`.
    fn told(&self, judge: &MatchJudge, margins: &[f64]) -> Parts {
        let versions = self.versions.len();
        let every = self.fights.len() * versions;
        let (every, smaller) = margins.split_at_checked(every).unwrap_or_default();
        let rows = || self.fights.iter().zip(every.chunks(versions.max(1)));
        let less = |one, other| paired(one, other, |one: f64, other: f64| one - other);
        let of = |version: usize| {
            self.often(|scene| {
                let there = rows().filter(|((at, _), _)| *at == scene);
                there.filter_map(|(_, row)| row.get(version)).sum()
            })
        };
        let gain = |row: &[f64]| match row {
            [bare, whole, ..] => whole - bare,
            _ => 0.0,
        };
        let lost = |(enemy, at): (usize, &usize)| {
            let by_scene = self.often(|scene| {
                let there = rows().filter(|((there, fight), _)| {
                    *there == scene && fight.sides.enemies.contains(at)
                });
                let with: f64 = there.map(|(_, row)| gain(row)).sum();
                let fewer = self.fewer.iter().zip(smaller.chunks(EFFECTS - 1));
                let left = fewer.filter(|((gone, there, _), _)| *gone == enemy && *there == scene);
                with - left.map(|(_, row)| gain(row)).sum::<f64>()
            });
            Some((judge.party.people.get(*at)?.champion.clone(), by_scene))
        };
        let (bare, whole) = (of(BARE), of(WHOLE));
        let taken = self.names.iter().enumerate();
        let effects = taken.map(|(at, name)| (name.to_string(), less(whole, of(EFFECTS + at))));
        let named = judge.party.named.iter().enumerate();
        Parts {
            scenes: less(whole, bare),
            by_scene: ByScene {
                enemies: most_first(named.filter_map(lost).collect()),
                stats: less(of(NUMBERS), bare),
                effects: most_first(effects.collect()),
            },
            calls: margins.len(),
        }
    }

    /// What is worth `of` in one fight of each kind, by how often they come up.
    fn often(&self, of: impl Fn(Scene) -> f64) -> [f64; 3] {
        Scene::ALL.map(|scene| of(scene) * scene.of(&self.look.weights))
    }
}

/// Each item against an empty place. All of their fights go in one list, so that no thread waits
/// for the last fight of an item.
pub(super) fn parts<'b>(judge: &MatchJudge<'b>, looks: &[Look<'b>], threads: usize) -> Vec<Parts> {
    let looks: Vec<&Look> = looks.iter().collect();
    let taken = parallel::map(threads, &looks, |look| Taken::new(judge, look));
    let bouts: Vec<Vec<(&Fight, &Me)>> = taken.iter().map(Taken::bouts).collect();
    let all: Vec<(&Fight, &Me)> = bouts.iter().flatten().copied().collect();
    let margins = parallel::map(threads, &all, |(fight, me)| {
        let margin = me.at(fight).map(|me| fight.margin(me, judge.ring()));
        margin.unwrap_or(0.0) * fight.share
    });
    let mut left = margins.into_iter();
    let own = taken.iter().zip(&bouts).map(|(taken, bouts)| {
        let margins: Vec<f64> = left.by_ref().take(bouts.len()).collect();
        taken.told(judge, &margins)
    });
    own.collect()
}
