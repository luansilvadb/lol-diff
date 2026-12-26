//! Which ability to rank up at each level: by the same measure the purchases are weighed with, over
//! the fights of every level still to come.

mod advice;
mod ask;
mod choose;
mod orders;
mod rules;

pub use advice::{advise_skills, advise_skills_with, try_advise_skills, SkillAdvice};
pub(crate) use choose::{choose, letters};
pub(crate) use orders::Course;
pub(crate) use rules::{Ranks, Rules};
