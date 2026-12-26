//! The counter list of one role and lane enemy.

use ::engine::screens::{draft_board, DraftRequest, DraftSeat};
use ::engine::{Db, EngineError};

pub(super) fn counter_problem(db: &Db, role: &str, enemy: Option<&str>) -> Result<Option<String>, EngineError> {
    let seat = |id: &str| DraftSeat { champion_id: Some(id.into()), role: Some(role.into()), ..DraftSeat::default() };
    let enemies = enemy.map(seat).into_iter().collect();
    let request = DraftRequest { enemies, my_role: role.into(), ..DraftRequest::default() };
    let picks = draft_board(db, &request, &[])?.all;
    if picks.iter().any(|pick| db.champion(&pick.id).is_none()) {
        return Ok(Some("counter list names an unknown champion".into()));
    }
    if picks.iter().any(|pick| !(0.0..=100.0).contains(&pick.score)) {
        return Ok(Some("counter list with a score out of bounds".into()));
    }
    // Without the pairs, which `validate` tells, the list is whoever plays the lane.
    let free = |id: &str| enemy != Some(id);
    let candidates = match db.draft() {
        Some(table) => table.picks.iter().any(|pick| pick.lane == role && free(&pick.champion)),
        None => db.champions().iter().any(|one| one.positions.iter().any(|lane| lane == role) && free(&one.id)),
    };
    Ok((candidates && picks.is_empty()).then(|| "empty counter list".into()))
}
