//! What one question is weighed against: the player, the minutes ahead and the trips to base.

use crate::catalog::Catalog;
use crate::config::Config;
use crate::economy::income::projected_gold;
use crate::margin::Handicap;
use crate::parallel;
use crate::request::Request;
use crate::timeline::{visit_times, Opening, Player, Timeline, FIRST_WAIT};
use crate::value::clock::Clock;
use crate::value::memo::Evaluator;
use crate::value::profile::{stock, values, Profile, Stock};

/// Income to come is a guess: a path is valued as it goes with income slower, as usual and
/// faster, each with its share. One run each, so that no single trip to base decides whether
/// an item is ready: it is what keeps the first purchase from swinging with a little gold.
const INCOMES: [(f64, f64); 3] = [(0.8, 0.25), (1.0, 0.5), (1.2, 0.25)];

pub(crate) struct Context<'a> {
    pub catalog: &'a Catalog,
    pub player: Player,
    pub clock: Clock,
    pub config: Config,
    /// The path is only asked for to know about what is held when: which of two first items as good
    /// as each other leads does not matter.
    pub rough: bool,
    /// What the rarer choices have to be ahead by.
    pub handicap: Handicap,
    /// Minute of the first trip to base.
    pub first_visit: f64,
    pub visits: Vec<f64>,
    /// Gold that would be at hand by each visit if nothing were bought.
    pub money: Vec<f64>,
}

/// Numbers from a live game can be missing or broken; none may poison the sums.
fn sane(value: f64) -> f64 {
    if value.is_finite() {
        value.max(0.0)
    } else {
        0.0
    }
}

/// Gold that would be at hand by each visit if nothing were bought.
fn money(player: &Player, visits: &[f64]) -> Vec<f64> {
    let by = |&at: &f64| {
        let total = projected_gold(player.lane, player.minute, player.earned, at);
        player.gold + total - player.earned
    };
    visits.iter().map(by).collect()
}

impl<'a> Context<'a> {
    pub fn new(catalog: &'a Catalog, request: &Request, config: &Config) -> Self {
        let mut player = request.player.clone();
        player.minute = sane(player.minute).min(90.0);
        player.gold = sane(player.gold);
        player.earned = sane(player.earned).max(player.gold);
        let clock = Clock::new(player.minute, player.lane, &request.situation);
        let wait = if request.in_base { 0.0 } else { FIRST_WAIT };
        let first_visit = player.minute + wait;
        let horizon = clock.points.last().map_or(first_visit, |p| p.minute);
        let visits = visit_times(first_visit, horizon);
        let money = money(&player, &visits);
        Context {
            catalog,
            player,
            clock,
            config: *config,
            rough: false,
            handicap: request.handicap.clone(),
            first_visit,
            visits,
            money,
        }
    }

    /// The same match with my gold `factor` times what it is, and what I hold as it is.
    pub fn with_gold(&self, factor: f64) -> Context<'a> {
        let mut player = self.player.clone();
        let more = player.earned * (factor - 1.0);
        player.earned += more;
        player.gold = (player.gold + more).max(0.0);
        Context {
            money: money(&player, &self.visits),
            player,
            catalog: self.catalog,
            clock: self.clock.clone(),
            config: self.config,
            rough: self.rough,
            handicap: self.handicap.clone(),
            first_visit: self.first_visit,
            visits: self.visits.clone(),
        }
    }

    pub fn horizon(&self) -> f64 {
        self.clock
            .points
            .last()
            .map_or(self.player.minute, |p| p.minute)
    }

    pub fn timeline(&self, order: &[u32], opening: Opening<'_>) -> Timeline {
        Timeline::run(self.catalog, &self.player, order, opening, self.horizon())
    }

    /// An order followed trip by trip at each of the incomes it is valued at.
    fn paced(&self, order: &[u32], opening: Opening<'_>) -> [Timeline; 3] {
        let until = self.horizon();
        INCOMES.map(|(income, _)| {
            Timeline::run_paced(self.catalog, &self.player, order, opening, until, income)
        })
    }

    fn weigh(&self, eval: &mut Evaluator<'_>, timelines: &[Timeline; 3]) -> Profile {
        let mut profile = Profile::default();
        for (timeline, (_, share)) in timelines.iter().zip(INCOMES) {
            // An inventory with nothing piling up reads the same at every minute it is held.
            let mut read: Vec<Option<Stock>> = vec![None; timeline.states()];
            for point in &self.clock.points {
                let state = timeline.state_at(point.minute);
                let Some(known) = read.get_mut(state) else {
                    continue;
                };
                let held = known.unwrap_or_else(|| {
                    let held = timeline.held_at(self.catalog, point.minute);
                    let held = stock(self.catalog, eval, held);
                    if !timeline.grows(self.catalog, state) {
                        *known = Some(held);
                    }
                    held
                });
                profile.add(held, point, point.weight * share);
            }
        }
        profile
    }

    /// The values of orders, parts and stacks included, asked in one batch. Each order comes
    /// with how its first trip goes.
    pub fn valued(
        &self,
        eval: &mut Evaluator<'_>,
        orders: &[(&[u32], Opening<'_>)],
    ) -> Vec<Profile> {
        // A thread is not worth starting for a single order.
        let threads = self.config.threads.min(orders.len() / 2);
        let timelines = parallel::map(threads, orders, |&(order, opening)| {
            self.paced(order, opening)
        });
        let weighed = timelines.iter().zip(orders).map(|(timeline, (order, _))| {
            let mut profile = self.weigh(eval, timeline);
            profile.bonus -= self.doubt(order);
            profile
        });
        weighed.collect()
    }

    /// What `order` has to be ahead by for how rare what is in it is.
    pub fn doubt(&self, order: &[u32]) -> f64 {
        self.handicap.path(self.catalog, &self.player.owned, order)
    }

    /// The full value of several orders.
    pub fn exact(&self, eval: &mut Evaluator<'_>, orders: &[Vec<u32>]) -> Vec<f64> {
        let asked: Vec<(&[u32], Opening<'_>)> = orders
            .iter()
            .map(|order| (order.as_slice(), Opening::At(self.first_visit)))
            .collect();
        let profiles = self.valued(eval, &asked);
        values(eval, &profiles)
    }
}
