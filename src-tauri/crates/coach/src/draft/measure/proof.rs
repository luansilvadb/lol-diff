//! What a table of strength says of matches it was not made from.

use gamedata::DamageType;

use super::super::damage::{only, Damage, DEALERS};
use super::super::strength::{Measured, Strength};
use super::ahead::{ahead, Ahead};
use super::played::Played;
use super::told::{curve, picks, slope, Came, Told};
use crate::known::LANES;

/// How often a guess was right, in 100.
#[derive(Clone, Copy, Debug)]
pub struct Guessed {
    /// By what the champions of each side are worth, whoever they meet.
    pub alone: Measured,
    /// Knowing also who faces whom, as far as the table keeps it.
    pub whole: Measured,
}

#[derive(Clone, Debug)]
pub struct Proof {
    pub matches: usize,
    /// How often the side of the map that wins more won, in 100. The draft says nothing here.
    pub side: Measured,
    /// How often the team the table prefers won.
    pub won: Guessed,
    /// The same, knowing also the side of the map of each.
    pub won_with_side: Measured,
    /// How often the one it prefers in each lane had more gold at 14 minutes.
    pub ahead: [Guessed; 5],
    /// The notes in whole wins, as they are shown, from the worst to the best, and wins in 100
    /// over the usual that came of them.
    pub curve: Vec<Told>,
    /// Wins in 100 that each one said brought: 1 for a note that says exactly what happens.
    pub slope: Measured,
    /// Those shown as counters, as the one who does well: gold beyond what both usually have.
    pub counters: Told,
    /// Teams with only physical damage and with only magic: wins in 100 beyond what their
    /// champions explain.
    pub one_type: [Told; 2],
}

/// How often a guess was right, in 100. One that prefers nobody is half right.
fn right(all: impl Iterator<Item = (f64, bool)>) -> Measured {
    Measured::mean(all.map(|(said, happened)| match said {
        0.0 => 50.0,
        _ if (said > 0.0) == happened => 100.0,
        _ => 0.0,
    }))
}

/// What a pair shown as a counter said of this lane, and what came of it.
fn counter(table: &Strength, one: &Played, seat: usize) -> Option<Came> {
    let lane = LANES[seat];
    let two = [0, 1].map(|side: usize| one.sides[side][seat].as_str());
    let pairs = table.lane(lane).pairs.as_ref()?;
    let gold = pairs.between(two[0], two[1])?.gold;
    let [mine, theirs] = one.at14.as_ref()?.map(|side| side[seat][0]);
    let [me, other] = [table.own(two[0], lane)?, table.own(two[1], lane)?];
    let left = mine - theirs - (me.gold.worth - other.gold.worth);
    let came = (gold.worth.abs(), left * gold.worth.signum());
    gold.is_proven().then_some(came)
}

/// `side`: how often the first side wins, whoever plays.
pub fn prove(table: &Strength, side: f64, judged: &[&Played], damage: Damage) -> Proof {
    let said = judged.iter().map(|one| ahead(table, &one.sides, damage));
    let said: Vec<Ahead> = said.collect();
    let all = || judged.iter().zip(&said);
    let first = |one: &Played| one.won == 0;
    let won = |of: fn(&Ahead) -> f64| right(all().map(|(one, said)| (of(said), first(one))));
    let lane = |lane: usize, of: fn([f64; 2]) -> f64| {
        right(all().filter_map(|(one, said)| {
            let [mine, theirs] = one.at14.as_ref()?.map(|side| side[lane][0]);
            let more = of([said.gold[lane], said.pairs[lane][0]]);
            (mine != theirs).then_some((more, mine > theirs))
        }))
    };
    let one_type = |of: DamageType| {
        let cost = table.one_type(of).unwrap_or(0.0);
        let deals = move |team: &[String; 5]| {
            only(team.iter().take(DEALERS).map(|id| damage(id))) == Some(of)
        };
        Told::of(all().flat_map(|(one, said)| {
            let left = one.wins(0) - side - said.whole();
            let sides = one.sides.iter().zip([left, -left]);
            sides
                .filter(move |(team, _)| deals(team))
                .map(move |(_, left)| (cost, cost + left))
        }))
    };
    let more = side - 50.0;
    let notes = judged.iter().map(|one| picks(table, side, one, damage));
    let notes: Vec<Vec<Came>> = notes.collect();
    let met = judged
        .iter()
        .flat_map(|one| (0..LANES.len()).filter_map(|at| counter(table, one, at)));
    Proof {
        matches: judged.len(),
        side: right(judged.iter().map(|one| (more, first(one)))),
        won: Guessed {
            alone: won(|said| said.wins),
            whole: won(Ahead::whole),
        },
        won_with_side: right(all().map(|(one, said)| (more + said.whole(), first(one)))),
        ahead: std::array::from_fn(|at| Guessed {
            alone: lane(at, |[alone, _]| alone),
            whole: lane(at, |[alone, met]| alone + met),
        }),
        curve: curve(&notes),
        slope: slope(&notes),
        counters: Told::of(met),
        one_type: [DamageType::Ad, DamageType::Ap].map(one_type),
    }
}
