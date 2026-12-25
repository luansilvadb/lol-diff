//! The counter list of one role and lane enemy.

use ::engine::{suggest_counters, CounterRequest, Db, EngineError, Field};

pub(super) fn counter_problem(db: &Db, role: &str, enemy: Option<&str>) -> Result<Option<String>, EngineError> {
    let request = CounterRequest {
        role: Field::Value(role.to_string()),
        enemy_id: Field::from(enemy.map(String::from)),
        ..CounterRequest::default()
    };
    let picks = suggest_counters(db, &request)?;
    if picks.iter().any(|pick| db.champion(&pick.id).is_none()) {
        return Ok(Some("counter list names an unknown champion".into()));
    }
    let candidates = db
        .champions()
        .iter()
        .any(|champion| Some(champion.id.as_str()) != enemy && champion.positions.iter().any(|position| position == role));
    Ok((candidates && picks.is_empty()).then(|| "empty counter list".into()))
}
