//! The sweep: every champion, position and lane enemy, then every role's counter list. It tells
//! the robot whether a database breaks the engine and how much of the main builds it changes.

use std::collections::BTreeSet;

use ::engine::Db;
use gamedata::ROLES;

use super::build_check::{build, main_build, problem_of, published_build};
use super::counter_check::counter_problem;
use super::{guarded, EngineFailure, EngineReport};

// No enemy, then one of each kind of lane threat.
const ENEMIES: [Option<&str>; 5] = [None, Some("Darius"), Some("Ahri"), Some("Jinx"), Some("Leona")];

#[derive(Default)]
struct Sweep {
    total: u32,
    failures: Vec<EngineFailure>,
    compared: u32,
    same: u32,
    changed: BTreeSet<String>,
}

impl Sweep {
    fn computed(&mut self, champion: Option<&str>, role: Option<&str>, enemy: Option<&str>, problem: Option<String>) {
        self.total += 1;
        let Some(reason) = problem else { return };
        let owned = |text: Option<&str>| text.map(String::from);
        self.failures.push(EngineFailure { champion: owned(champion), role: owned(role), enemy: owned(enemy), reason });
    }

    fn builds(&mut self, db: &Db, before: Option<&Db>, enemies: &[Option<&str>]) {
        for champion in db.champions() {
            let mut roles: Vec<Option<&str>> = champion.positions.iter().map(|role| Some(role.as_str())).collect();
            // A champion without a position still has to get a build.
            if roles.is_empty() {
                roles.push(None);
            }
            let id = champion.id.as_str();
            for role in roles {
                for &enemy in enemies {
                    let problem = match guarded(|| build(db, id, role, enemy)) {
                        Ok(now) => {
                            if let Some(was) = before.and_then(|before| published_build(before, id, role, enemy)) {
                                self.compared += 1;
                                if was == main_build(&now) {
                                    self.same += 1;
                                } else {
                                    self.changed.insert(id.to_string());
                                }
                            }
                            problem_of(db, &now)
                        }
                        Err(reason) => Some(reason),
                    };
                    self.computed(Some(id), role, enemy, problem);
                }
            }
        }
    }

    // Champion and position of the published database that this one no longer has: their builds
    // are gone, which is a change. Left out, losing positions would raise the share that stayed.
    fn lost(&mut self, db: &Db, before: &Db, enemies: u32) {
        for champion in before.champions() {
            let kept = db.champion(&champion.id).map(|kept| &kept.positions);
            for _ in champion.positions.iter().filter(|role| !kept.is_some_and(|kept| kept.contains(role))) {
                self.compared += enemies;
                self.changed.insert(champion.id.clone());
            }
        }
    }
}

pub fn check_engine(db: &Db, before: Option<&Db>) -> EngineReport {
    let enemies: Vec<Option<&str>> =
        ENEMIES.into_iter().filter(|enemy| enemy.is_none_or(|id| db.champion(id).is_some())).collect();
    let mut sweep = Sweep::default();
    sweep.builds(db, before, &enemies);
    if let Some(before) = before {
        sweep.lost(db, before, enemies.len() as u32);
    }
    for role in ROLES {
        for &enemy in &enemies {
            let problem = guarded(|| counter_problem(db, role, enemy)).unwrap_or_else(Some);
            sweep.computed(None, Some(role), enemy, problem);
        }
    }
    let Sweep { total, mut failures, compared, same, changed } = sweep;
    if db.champions().is_empty() {
        failures.push(EngineFailure { reason: "no champions".into(), ..EngineFailure::default() });
    }
    let same_percent = (compared > 0).then(|| (1000.0 * f64::from(same) / f64::from(compared)).round() / 10.0);
    EngineReport { total, failures, compared, same_percent, changed: changed.into_iter().collect() }
}
