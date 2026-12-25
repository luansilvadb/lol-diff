//! The state of the match as the planner weighs its three scenes.

use advisor::{Kind, Situation, Threat};

use crate::judge::MatchJudge;
use crate::known::Match;

/// Towers usually down by a minute, both sides: what the planner itself takes as usual, so that
/// not knowing them moves nothing.
pub(crate) fn usual_towers(minute: f64) -> u32 {
    ((minute - 10.0) * 0.45).clamp(0.0, 22.0).round() as u32
}

/// `at` is the minute the enemies' reach is read at.
pub(crate) fn situation(judge: &MatchJudge, known: &Match, minute: f64, at: f64) -> Situation {
    let party = &judge.party;
    let stage = judge.stage(at);
    let of = |ids: fn(&crate::lineup::Lineup) -> &Vec<usize>| -> f64 {
        let lineups = party.lineups.iter();
        let sum: f64 = lineups
            .flat_map(|lineup| ids(lineup).iter())
            .map(|&at| party.people[at].lead())
            .sum();
        sum / party.lineups.len().max(1) as f64
    };
    let threats = party.named.iter().map(|&at| Threat {
        lead: party.people[at].lead(),
        reach: stage.reach.get(&at).copied().unwrap_or(0.0),
    });
    let catalog = &judge.book.catalog;
    let finished = |id: u32| {
        catalog
            .get(id)
            .is_some_and(|i| matches!(i.kind, Kind::Finished | Kind::Transformed))
    };
    let seen = known.enemies.iter().filter_map(|seat| seat.items.as_ref());
    Situation {
        towers_down: known.towers_down.unwrap_or_else(|| usual_towers(minute)),
        gold_lead: judge.me.lead() + of(|l| &l.allies) - of(|l| &l.enemies),
        threats: threats.collect(),
        enemy_items: seen.flatten().filter(|item| finished(item.id)).count() as u32,
    }
}
