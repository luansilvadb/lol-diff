//! An item taken apart: the same fights without it, without one of its effects, and without one
//! of the enemies.

use std::cmp::Ordering;
use std::sync::atomic::AtomicUsize;

use advisor::Held;
use combat::{Ability, Fighter};
use fighters::Origins;

use crate::judge::{counted, Fight, MatchJudge};
use crate::parallel;

/// What I hold when the item is not there.
pub(super) struct Without {
    /// The item, as it is by then.
    pub id: u32,
    pub held: Held,
}

pub(super) struct Parts {
    pub scenes: [f64; 3],
    pub enemies: Vec<(String, f64)>,
    pub stats: f64,
    pub effects: Vec<(String, f64)>,
    pub calls: usize,
}

/// A version of me, alone and in company: what only helps company is not there for one alone.
struct Me([Option<Fighter>; 2]);

/// The places of the versions every item has; one for each effect taken out comes after them.
const BARE: usize = 0;
const WHOLE: usize = 1;
const NUMBERS: usize = 2;
const EFFECTS: usize = 3;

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

fn most_first(list: &mut [(String, f64)]) {
    let by_worth = |a: &(String, f64), b: &(String, f64)| -> Ordering {
        b.1.total_cmp(&a.1).then_with(|| a.0.cmp(&b.0))
    };
    list.sort_by(by_worth);
}

impl Parts {
    /// `held` against what I hold without the item, each scene coming up as often as `weights`
    /// says.
    pub fn of(
        judge: &MatchJudge,
        (held, without): (&Held, &Without),
        weights: [f64; 3],
        minute: f64,
        threads: usize,
    ) -> Parts {
        let stage = judge.stage(minute);
        let bodies = [stage.alone.as_ref(), stage.joined.as_ref()];
        let whole = bodies.map(|body| Some(body?.explained(held)));
        let less = |names: &[&str]| {
            Me([0, 1].map(|at| whole[at].as_ref().map(|whole| stripped(whole, names))))
        };
        let names = effects_of(judge, without.id, &whole);
        let bare = Me(bodies.map(|body| Some(body?.with(&without.held))));
        let mut mine = vec![bare, less(&[]), less(&names)];
        mine.extend(names.iter().map(|&name| less(&[name])));

        let asked = counted(weights);
        let fights: Vec<(usize, &Fight)> = (0..3)
            .filter(|&scene| asked[scene])
            .flat_map(|scene| stage.fights[scene].iter().map(move |fight| (scene, fight)))
            .collect();
        // An enemy who was all there was takes the fight away, and what the item did in it.
        let named = &judge.party.named;
        let fewer: Vec<(usize, usize, Fight)> = fights
            .iter()
            .flat_map(|&(scene, fight)| {
                let gone = named.iter().enumerate();
                gone.filter_map(move |(enemy, &at)| Some((enemy, scene, fight.less(at)?)))
            })
            .collect();

        let every = fights
            .iter()
            .flat_map(|&(_, fight)| mine.iter().map(move |me| (fight, me)));
        let with_or_not = &mine[BARE..=WHOLE];
        let smaller = fewer
            .iter()
            .flat_map(|(_, _, fight)| with_or_not.iter().map(move |me| (fight, me)));
        let bouts: Vec<(&Fight, &Me)> = every.chain(smaller).collect();
        let refused = AtomicUsize::new(0);
        let margins = parallel::map(threads, &bouts, |(fight, me)| {
            let me = me.0[usize::from(!fight.alone())].as_ref();
            me.map_or(0.0, |me| {
                fight.margin(me, judge.simulator(), &refused) * fight.share
            })
        });
        let (whole_fights, smaller) = margins.split_at(fights.len() * mine.len());

        let mut totals = vec![[0.0; 3]; mine.len()];
        let mut lost = vec![0.0; named.len()];
        for (&(scene, fight), margins) in fights.iter().zip(whole_fights.chunks(mine.len())) {
            for (total, margin) in totals.iter_mut().zip(margins) {
                total[scene] += weights[scene] * margin;
            }
            let gain = weights[scene] * (margins[WHOLE] - margins[BARE]);
            for (lost, at) in lost.iter_mut().zip(named) {
                *lost += if fight.sides.enemies.contains(at) {
                    gain
                } else {
                    0.0
                };
            }
        }
        for ((enemy, scene, _), margins) in fewer.iter().zip(smaller.chunks(2)) {
            lost[*enemy] -= weights[*scene] * (margins[WHOLE] - margins[BARE]);
        }

        let total = |version: usize| totals[version].iter().sum::<f64>();
        let champion = |&at: &usize| judge.party.people[at].champion.clone();
        let mut enemies: Vec<(String, f64)> = named.iter().map(champion).zip(lost).collect();
        most_first(&mut enemies);
        let taken = names.iter().enumerate();
        let mut effects: Vec<(String, f64)> = taken
            .map(|(at, name)| (name.to_string(), total(WHOLE) - total(EFFECTS + at)))
            .collect();
        most_first(&mut effects);
        Parts {
            scenes: std::array::from_fn(|scene| totals[WHOLE][scene] - totals[BARE][scene]),
            enemies,
            stats: total(NUMBERS) - total(BARE),
            effects,
            calls: bouts.len(),
        }
    }
}

/// The effects of the item that made it into the fighter. A piece that only raises numbers leaves
/// nothing there to take out, and counts with the numbers.
fn effects_of<'b>(
    judge: &MatchJudge<'b>,
    id: u32,
    me: &[Option<(Fighter, Origins)>; 2],
) -> Vec<&'b str> {
    let mut names: Vec<&str> = Vec::new();
    let sheet = judge.book.items.iter().find(|sheet| sheet.id == id);
    for piece in sheet.iter().flat_map(|sheet| &sheet.pieces) {
        let origins = me.iter().flatten().map(|(_, origins)| origins);
        let mut from = origins.flat_map(|o| o.effects.iter().chain(&o.abilities));
        if !names.contains(&piece.name.as_str()) && from.any(|name| *name == piece.name) {
            names.push(&piece.name);
        }
    }
    names
}
