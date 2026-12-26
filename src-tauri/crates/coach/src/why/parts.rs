//! An item taken apart: the same fights without it, without one of its effects, and without one
//! of the enemies.

use std::cmp::Ordering;

use advisor::Scene;
use combat::{Ability, Fighter};
use fighters::Origins;

use super::look::Look;
use crate::judge::{Fight, MatchJudge};
use crate::parallel;

pub(super) struct Parts {
    pub scenes: [f64; 3],
    pub enemies: Vec<(String, f64)>,
    pub stats: f64,
    pub effects: Vec<(String, f64)>,
    pub calls: usize,
}

/// A version of me, alone and in company: what only helps company is not there for one alone.
struct Me {
    alone: Option<Fighter>,
    joined: Option<Fighter>,
}

/// The first three versions every item has; one for each effect taken out comes after them.
const BARE: usize = 0;
const WHOLE: usize = 1;
const NUMBERS: usize = 2;
const EFFECTS: usize = 3;

/// An item ready to be taken apart.
struct Taken<'l, 'b> {
    look: &'l Look<'b>,
    names: Vec<&'l str>,
    versions: Vec<Me>,
    fights: Vec<(Scene, &'l Fight)>,
    /// The same without one of the known enemies, by the place of that one.
    fewer: Vec<(usize, Scene, Fight)>,
}

/// `fighter` without what comes from any of `names`. Abilities are blanked and not removed: the
/// rest of the fighter knows them by their place in the list.
fn stripped((fighter, origins): &(Fighter, Origins), names: &[&str]) -> Fighter {
    let gone = |from: Option<&String>| from.is_some_and(|name| names.contains(&name.as_str()));
    let mut out = fighter.clone();
    for (at, ability) in out.abilities.iter_mut().enumerate() {
        if gone(origins.abilities.get(at)) {
            *ability = Ability::default();
        }
    }
    let mut from = origins.effects.iter();
    out.effects.retain(|_| !gone(from.next()));
    out
}

fn most_first(mut list: Vec<(String, f64)>) -> Vec<(String, f64)> {
    let by_worth = |a: &(String, f64), b: &(String, f64)| -> Ordering {
        b.1.total_cmp(&a.1).then_with(|| a.0.cmp(&b.0))
    };
    list.sort_by(by_worth);
    list
}

/// The effects of the item that made it into the fighter. A piece that only raises numbers leaves
/// nothing there to take out, and counts with the numbers.
fn effects_of<'b>(
    judge: &MatchJudge<'b>,
    id: u32,
    me: [&Option<(Fighter, Origins)>; 2],
) -> Vec<&'b str> {
    let mut names: Vec<&str> = Vec::new();
    let sheet = judge.book.items.iter().find(|sheet| sheet.id == id);
    for piece in sheet.iter().flat_map(|sheet| &sheet.pieces) {
        let origins = me.into_iter().flatten().map(|(_, origins)| origins);
        let mut from = origins.flat_map(|o| o.effects.iter().chain(&o.abilities));
        if !names.contains(&piece.name.as_str()) && from.any(|name| *name == piece.name) {
            names.push(&piece.name);
        }
    }
    names
}

impl<'l, 'b> Taken<'l, 'b> {
    fn new(judge: &'l MatchJudge<'b>, look: &'l Look<'b>) -> Taken<'l, 'b> {
        let (alone, joined) = (look.stage.alone.as_ref(), look.stage.joined.as_ref());
        let whole = [alone, joined].map(|body| Some(body?.explained(&look.held)));
        let [whole_alone, whole_joined] = &whole;
        let names = effects_of(judge, look.id, [whole_alone, whole_joined]);
        let less = |names: &[&str]| Me {
            alone: whole_alone.as_ref().map(|me| stripped(me, names)),
            joined: whole_joined.as_ref().map(|me| stripped(me, names)),
        };
        let bare = Me {
            alone: alone.map(|body| body.judged(&look.without)),
            joined: joined.map(|body| body.judged(&look.without)),
        };
        let mut versions = vec![bare, less(&[]), less(&names)];
        versions.extend(names.iter().map(|&name| less(&[name])));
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
        let (weights, versions) = (&self.look.weights, self.versions.len());
        let every = self.fights.len() * versions;
        let (every, smaller) = margins.split_at_checked(every).unwrap_or_default();
        let rows = || self.fights.iter().zip(every.chunks(versions.max(1)));
        let by_scene = |version: usize| {
            Scene::ALL.map(|scene| {
                let there = rows().filter(|((at, _), _)| *at == scene);
                let sum: f64 = there.filter_map(|(_, row)| row.get(version)).sum();
                sum * scene.of(weights)
            })
        };
        let gain = |row: &[f64]| match row {
            [bare, whole, ..] => whole - bare,
            _ => 0.0,
        };
        let lost = |(enemy, at): (usize, &usize)| {
            let there = rows().filter(|((_, fight), _)| fight.sides.enemies.contains(at));
            let with: f64 = there.map(|((s, _), row)| s.of(weights) * gain(row)).sum();
            let fewer = self.fewer.iter().zip(smaller.chunks(EFFECTS - 1));
            let fewer = fewer.filter(|((gone, _, _), _)| *gone == enemy);
            let left: f64 = fewer
                .map(|((_, s, _), row)| s.of(weights) * gain(row))
                .sum();
            Some((judge.party.people.get(*at)?.champion.clone(), with - left))
        };
        let total = |version: usize| by_scene(version).iter().sum::<f64>();
        let (bare, whole) = (by_scene(BARE), by_scene(WHOLE));
        let taken = self.names.iter().enumerate();
        let effects = taken.map(|(at, name)| {
            let left = total(WHOLE) - total(EFFECTS + at);
            (name.to_string(), left)
        });
        let named = judge.party.named.iter().enumerate();
        Parts {
            scenes: advisor::paired(whole, bare, |whole, bare| whole - bare),
            enemies: most_first(named.filter_map(lost).collect()),
            stats: total(NUMBERS) - total(BARE),
            effects: most_first(effects.collect()),
            calls: margins.len(),
        }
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
        let me = if fight.alone() { &me.alone } else { &me.joined };
        let margin = me.as_ref().map(|me| fight.margin(me, judge.ring()));
        margin.unwrap_or(0.0) * fight.share
    });
    let mut left = margins.into_iter();
    let own = taken.iter().zip(&bouts).map(|(taken, bouts)| {
        let margins: Vec<f64> = left.by_ref().take(bouts.len()).collect();
        taken.told(judge, &margins)
    });
    own.collect()
}
