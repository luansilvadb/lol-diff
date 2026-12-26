//! Everything the app may ask, asked at once and with little work.

use coach::{
    try_advise, try_advise_perks, try_advise_skills, why_all, Effort, Match, Problem, Typical,
};
use fighters::Sheets;

use super::{effort, midgame, team, Draw, World};

pub fn least() -> Effort {
    let mut least = effort();
    least.lineups = 2;
    least.planner.budget = 1;
    least
}

/// Asks for everything there is to ask for.
pub fn ask(
    sheets: &Sheets,
    table: &Typical,
    known: &Match,
    effort: &Effort,
) -> Vec<Option<Problem>> {
    let answer = try_advise(sheets, table, known, effort);
    let order = answer.as_ref().map(|a| a.order.clone());
    let order = [order.unwrap_or_default(), vec![0, 1001, 3078, 3078]].concat();
    vec![
        answer.err(),
        try_advise_perks(sheets, table, known, effort).err(),
        try_advise_skills(sheets, table, known, effort).err(),
        why_all(sheets, table, known, &order, &order, effort).err(),
    ]
}

pub fn drawn(world: &World) -> Match {
    let mut draw = Draw::new(5);
    let mut mine = team(world, &mut draw, |_| true);
    let theirs = team(world, &mut draw, |_| true);
    midgame(mine.remove(2), mine, theirs)
}
