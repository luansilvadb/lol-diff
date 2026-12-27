//! Which ability to rank up at each level: by the same measure the purchases are weighed with, over
//! the fights of every level still to come, among the orders real players have tried.

mod advice;
mod ask;
mod choose;
mod first;
mod orders;
mod rules;
mod still;
mod tried;

pub use advice::{advise_skills_with, try_advise_skills, SkillAdvice};
pub(crate) use choose::{choose, letters};
pub(crate) use first::{finished_first, going_for};
pub(crate) use orders::Course;
pub(crate) use rules::{place, Ranks, Rules};
pub use still::skills_behind;
