//! The sweep: every champion, position and lane enemy, every usual build in a fight, then every
//! role's counter list. It tells the robot whether a database breaks the engine and how many of the
//! published builds it leaves behind.

use ::engine::Db;
use gamedata::ROLES;

use super::build_check::{build, problem_of};
use super::compare::{compare, Compared};
use super::counter_check::counter_problem;
use super::{guarded, table_check, EngineFailure, EngineReport};

// No enemy, then one of each kind of lane threat.
const ENEMIES: [Option<&str>; 5] = [None, Some("Darius"), Some("Ahri"), Some("Jinx"), Some("Leona")];

#[derive(Default)]
struct Sweep {
    total: u32,
    failures: Vec<EngineFailure>,
}

impl Sweep {
    fn computed(&mut self, champion: Option<&str>, role: Option<&str>, enemy: Option<&str>, problem: Option<String>) {
        self.total += 1;
        let Some(reason) = problem else { return };
        let owned = |text: Option<&str>| text.map(String::from);
        self.failures.push(EngineFailure { champion: owned(champion), role: owned(role), enemy: owned(enemy), reason });
    }

    fn builds(&mut self, db: &Db, enemies: &[Option<&str>]) {
        for champion in db.champions() {
            let mut roles: Vec<Option<&str>> = champion.positions.iter().map(|role| Some(role.as_str())).collect();
            // A champion without a position still has to get a build.
            if roles.is_empty() {
                roles.push(None);
            }
            let id = champion.id.as_str();
            for role in roles {
                for &enemy in enemies {
                    let problem = guarded(|| build(db, id, role, enemy)).map_or_else(Some, |now| problem_of(db, &now));
                    self.computed(Some(id), role, enemy, problem);
                }
            }
        }
    }
}

pub fn check_engine(db: &Db, before: Option<&Db>) -> EngineReport {
    let enemies: Vec<Option<&str>> =
        ENEMIES.into_iter().filter(|enemy| enemy.is_none_or(|id| db.champion(id).is_some())).collect();
    let mut sweep = Sweep::default();
    sweep.builds(db, &enemies);
    if let Some(book) = db.book() {
        let (tried, failures) = table_check::check(db, book);
        sweep.total += tried;
        sweep.failures.extend(failures);
    }
    for role in ROLES {
        for &enemy in &enemies {
            let problem = guarded(|| counter_problem(db, role, enemy)).unwrap_or_else(Some);
            sweep.computed(None, Some(role), enemy, problem);
        }
    }
    let Sweep { total, mut failures } = sweep;
    let Compared { compared, same, changed } = before.map(|before| compare(db, before)).unwrap_or_default();
    if db.champions().is_empty() {
        failures.push(EngineFailure { reason: "no champions".into(), ..EngineFailure::default() });
    }
    let same_percent = (compared > 0).then(|| (1000.0 * f64::from(same) / f64::from(compared)).round() / 10.0);
    EngineReport { total, failures, compared, same_percent, changed: changed.into_iter().collect() }
}
