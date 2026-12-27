//! The fights a purchase is looked at in: those of the engine a few minutes from now, or the one that
//! counts most of each kind.

use std::sync::Arc;

use advisor::{Held, Scene, Situation, SECONDS_PER_SPEED};

use crate::judge::{Fight, MatchJudge, Stage};

/// A kind of fight with less than this share of the minute is not looked at, as where the search of
/// `advisor` cuts its candidates.
const RARE: f64 = 0.1;

pub(super) struct Look<'a, 'b> {
    judge: &'a MatchJudge<'b>,
    stage: Arc<Stage<'b>>,
    minute: f64,
    /// By scene, fights a minute; those too rare are 0 and the others have their share.
    weights: [f64; 3],
}

impl<'a, 'b> Look<'a, 'b> {
    /// `ahead` is in minutes.
    pub fn new(judge: &'a MatchJudge<'b>, situation: &Situation, ahead: f64) -> Look<'a, 'b> {
        let now = judge.me.player.minute;
        let minute = now + ahead;
        let often = advisor::scene_weights(judge.me.lane, now, situation, minute);
        let all: f64 = often.iter().sum();
        let kept = often.map(|one| if one < RARE * all { 0.0 } else { one });
        let left: f64 = kept.iter().sum::<f64>().max(f64::MIN_POSITIVE);
        Look {
            stage: judge.stage(minute),
            judge,
            minute,
            weights: kept.map(|one| one * all / left),
        }
    }

    pub fn minute(&self) -> f64 {
        self.minute
    }

    /// Seconds a minute of holding `held`, by the `most` heaviest fights of each kind.
    pub fn worth(&self, held: &Held, most: usize) -> f64 {
        let ring = self.judge.ring();
        let body = |alone: bool| {
            let body = if alone {
                &self.stage.alone
            } else {
                &self.stage.joined
            };
            body.as_ref().map(|body| body.judged(held))
        };
        let (alone, joined) = (body(true), body(false));
        let margin = |fight: &Fight| {
            let me = if fight.alone() { &alone } else { &joined };
            me.as_ref().map_or(0.0, |me| fight.margin(me, ring))
        };
        let scene = |scene: Scene| {
            let weight = *scene.of(&self.weights);
            let mut fights: Vec<&Fight> = scene.of(&self.stage.fights).iter().collect();
            if weight <= 0.0 || fights.is_empty() {
                return 0.0;
            }
            fights.sort_by(|a, b| b.share.total_cmp(&a.share));
            fights.truncate(most);
            let share: f64 = fights.iter().map(|fight| fight.share).sum();
            let sum: f64 = fights.iter().map(|fight| fight.share * margin(fight)).sum();
            weight * sum / share.max(f64::MIN_POSITIVE)
        };
        Scene::ALL.map(scene).iter().sum::<f64>() + self.walking(held)
    }

    /// What speed is worth between fights, as `advisor` counts it.
    fn walking(&self, held: &Held) -> f64 {
        let catalog = &self.judge.book.catalog;
        let items = held.items().iter();
        let speed: f64 = items
            .filter_map(|one| Some(catalog.get(one.id)?.speed))
            .sum();
        speed * SECONDS_PER_SPEED
    }
}
