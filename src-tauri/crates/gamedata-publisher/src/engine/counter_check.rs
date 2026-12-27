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
    if picks.iter().any(|pick| !pick.score.is_finite()) {
        return Ok(Some("counter list with a score that is no number".into()));
    }
    let plays = |lanes: &[String]| lanes.iter().any(|lane| lane == role);
    let candidates = db.champions().iter().any(|one| plays(&one.positions) && enemy != Some(&*one.id));
    Ok((candidates && picks.is_empty()).then(|| "empty counter list".into()))
}
