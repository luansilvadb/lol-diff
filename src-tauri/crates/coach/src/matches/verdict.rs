//! What who won says about the value of a bag.

use std::collections::BTreeMap;

use crate::known::LANES;
use serde::Serialize;

use super::bag::Bag;
use super::equal::Equal;
use super::group::{Class, Situation};
use super::regress::{levelled, regress, Row};
use crate::clashes::Score;

/// Points of a hundred matches won for each second the simulator sees, in one group of bags.
#[derive(Clone, Debug, Serialize)]
pub struct Line {
    pub name: String,
    pub bags: usize,
    /// The whole bag in a fight of all ten, as the simulator says and as the engine counts it.
    pub team: Score,
    pub counted: Score,
    /// The same bag in the lane, beside `team`.
    pub duel: Score,
    /// How far apart two such bags usually are, in seconds: a point a second is worth that many
    /// between them.
    pub apart: f64,
    /// A second of `team` taken apart, by `PIECES`.
    pub parts: [Score; 3],
}

/// What gold put in plain numbers wins, against what is seen in it.
#[derive(Clone, Debug, Serialize)]
pub struct Gold {
    pub name: String,
    /// Points of a hundred matches for 1000 gold of defense and of damage, at the same price.
    pub points: [Score; 2],
    /// Seconds the simulator gives them, and what the engine counts of the defense.
    pub seconds: [f64; 2],
    pub defense_counted: f64,
}

#[derive(Clone, Debug, Serialize)]
pub struct Verdict {
    pub equal: Equal,
    pub lines: Vec<Line>,
    pub gold: Vec<Gold>,
}

/// A number for each champion in a lane at a minute.
pub(super) fn numbered<'b>(bags: &[&'b Bag]) -> Vec<u32> {
    let mut known: BTreeMap<(&'b str, usize, u64), u32> = BTreeMap::new();
    let mut all = Vec::with_capacity(bags.len());
    for &bag in bags {
        let next = known.len() as u32;
        let lane = LANES.iter().position(|lane| *lane == bag.lane);
        let key = (
            bag.champion.as_str(),
            lane.unwrap_or(0),
            bag.minute.to_bits(),
        );
        all.push(*known.entry(key).or_insert(next));
    }
    all
}

/// `figures` of each bag, less what `equal` and its group already say.
pub(super) fn rows<const N: usize>(
    bags: &[&Bag],
    equal: Equal,
    figures: impl Fn(&Bag) -> [f64; N],
) -> Vec<Row<N>> {
    let one = |(bag, group): (&&Bag, u32)| Row {
        game: bag.game,
        group,
        figures: figures(bag),
        won: 100.0 * f64::from(u8::from(bag.won)),
    };
    let rows: Vec<Row<N>> = bags.iter().zip(numbered(bags)).map(one).collect();
    levelled(&rows, &equal.of(bags))
}

fn line(name: &str, bags: &[&Bag], equal: Equal) -> Line {
    let whole = rows(bags, equal, |bag| [bag.value.team, bag.value.duel]);
    let counted = rows(bags, equal, |bag| [bag.value.counted, bag.value.duel]);
    let parted = rows(bags, equal, |bag| {
        let [defense, damage, effects] = bag.value.parts();
        [defense, damage, effects, bag.value.duel]
    });
    let [team, duel] = regress(&whole);
    let [counted, _] = regress(&counted);
    let [defense, damage, effects, _] = regress(&parted);
    let apart = whole.iter().map(|row| row.figures[0] * row.figures[0]);
    Line {
        name: name.to_string(),
        bags: team.count,
        team,
        counted,
        duel,
        apart: (apart.sum::<f64>() / whole.len().max(1) as f64).sqrt(),
        parts: [defense, damage, effects],
    }
}

fn gold(name: &str, bags: &[&Bag], equal: Equal) -> Gold {
    let all = rows(bags, equal, |bag| {
        [bag.stats.defense, bag.stats.damage, bag.value.effects()]
    });
    let [defense, damage, _] = regress(&all);
    let sum = |of: &dyn Fn(&Bag) -> f64| bags.iter().map(|bag| of(bag)).sum::<f64>();
    let each = |seconds: f64, gold: f64| if gold > 0.0 { seconds / gold } else { 0.0 };
    let paid = [sum(&|bag| bag.stats.defense), sum(&|bag| bag.stats.damage)];
    Gold {
        name: name.to_string(),
        points: [defense, damage],
        seconds: [
            each(sum(&|bag| bag.value.defense), paid[0]),
            each(sum(&|bag| bag.value.damage), paid[1]),
        ],
        defense_counted: each(sum(&|bag| bag.value.defense_counted()), paid[0]),
    }
}

/// Everything told of `bags`: all of them, by minute, by class and by how the match stood.
pub fn verdict(bags: &[&Bag], minutes: &[f64], equal: Equal) -> Verdict {
    let those = |keep: &dyn Fn(&Bag) -> bool| -> Vec<&Bag> {
        bags.iter().copied().filter(|bag| keep(bag)).collect()
    };
    let line = |name: &str, bags: &[&Bag]| line(name, bags, equal);
    let mut lines = vec![line("all", bags)];
    for &minute in minutes {
        lines.push(line(
            &format!("at minute {minute}"),
            &those(&|bag| bag.minute == minute),
        ));
    }
    for class in Class::ALL {
        lines.push(line(class.name(), &those(&|bag| bag.class == class)));
    }
    for situation in Situation::ALL {
        lines.push(line(
            situation.name(),
            &those(&|bag| bag.situation == situation),
        ));
    }
    let carries = those(&|bag| bag.class.carries());
    Verdict {
        equal,
        lines,
        gold: vec![
            gold("all", bags, equal),
            gold("marksmen, mages and assassins", &carries, equal),
        ],
    }
}

/// The two values of each bag, ready for `foretell`.
pub fn values(bags: &[&Bag], equal: Equal) -> Vec<Row<2>> {
    rows(bags, equal, |bag| [bag.value.team, bag.value.counted])
}
