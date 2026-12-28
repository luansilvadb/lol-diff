//! Puts together what a match was, what the engine said of it and what most people do.

use std::collections::BTreeMap;

use super::equal::FIGURES;
use super::made::Made;
use super::read::hidden;
use super::record::{Decision, Someone};
use super::told::{Spot, Told};
use super::weigh::Weighed;
use crate::draft::Strength;
use crate::matches::Class;

/// What is told of the matches wherever they are met: a number for each, and how strong champions are.
pub struct Teller<'a> {
    pub strength: &'a Strength,
    pub seed: u64,
    games: BTreeMap<u64, u32>,
}

/// Added to a share before it is measured by how many times larger another one is.
const LEAST_SHARE: f64 = 0.002;
/// The step of whatever is chosen before a match.
pub const BEFORE: usize = 0;
/// Gold is told in thousands.
const THOUSAND: f64 = 1000.0;

impl<'a> Teller<'a> {
    pub fn new(strength: &'a Strength, seed: u64) -> Teller<'a> {
        Teller {
            strength,
            seed,
            games: BTreeMap::new(),
        }
    }

    pub fn game(&mut self, key: u64) -> u32 {
        let next = self.games.len() as u32;
        *self.games.entry(key).or_insert(next)
    }

    /// Wins in a hundred that my five are over the other five, by what each champion wins in its lane.
    pub fn odds(&self, one: &Decision) -> f64 {
        let worth = |one: &Someone| {
            let own = one
                .lane()
                .and_then(|lane| self.strength.own(&one.champion, lane));
            own.map_or(0.0, |own| own.wins.worth)
        };
        let [mine, theirs] = one.sides().map(|side| side.iter().map(worth).sum::<f64>());
        mine - theirs
    }

    /// `one` as it was played, with nothing of the engine yet.
    pub fn bought(&mut self, one: &Decision, class: Class, made: &Made) -> Told {
        let half = hidden(one.key(), self.seed);
        let share = made.share(one.lane(), one.slot, half, one.pick);
        let me = one.mine();
        let taken = |of: fn(&[u32; 3]) -> f64| of(&one.until) + of(&one.after);
        Told {
            game: self.game(one.key()),
            spot: Spot::new(&me.champion, one.lane(), one.slot, class),
            tier: one.tier.clone(),
            hidden: half,
            equal: [
                one.minute(),
                me.gold / THOUSAND,
                one.lead[0].unwrap_or(0.0) / THOUSAND,
                one.team_lead() / THOUSAND,
                f64::from(me.level),
                self.odds(one),
                (share + LEAST_SHARE).ln(),
            ],
            won: one.won(),
            gold: one.lead[2]
                .zip(one.lead[0])
                .map(|(after, before)| after - before),
            score: Some(taken(|[kills, deaths, assists]| {
                f64::from(*kills) + f64::from(*assists) - f64::from(*deaths)
            })),
            pick: one.pick,
            ..Told::default()
        }
    }

    /// `one` with what most people make there and what the engine said. None where it said nothing.
    pub fn told(
        &mut self,
        (one, usual): (&Decision, u32),
        class: Class,
        made: &Made,
        said: &Weighed,
    ) -> Option<Told> {
        let best = said.best?;
        Some(Told {
            best,
            usual,
            times: made.times(one.slot, best),
            worth: said.close.clone(),
            ..self.bought(one, class, made)
        })
    }

    /// `one` with something brought to the match: what was, what the engine says and what most people
    /// do, and what the engine makes of a few. Before a match only the ten champions are known.
    pub fn brought(
        &mut self,
        one: &Decision,
        class: Class,
        made: &Made,
        [pick, best, usual]: [u32; 3],
        worth: Vec<(u32, f64)>,
    ) -> Told {
        let half = hidden(one.key(), self.seed);
        let share = made.share(one.lane(), BEFORE, half, pick);
        let mut equal = [0.0; FIGURES];
        let [.., odds, common] = &mut equal;
        (*odds, *common) = (self.odds(one), (share + LEAST_SHARE).ln());
        Told {
            game: self.game(one.key()),
            spot: Spot::new(&one.mine().champion, one.lane(), BEFORE, class),
            tier: one.tier.clone(),
            hidden: half,
            equal,
            won: one.won(),
            pick,
            best,
            usual,
            times: made.times(BEFORE, best),
            worth,
            ..Told::default()
        }
    }
}
