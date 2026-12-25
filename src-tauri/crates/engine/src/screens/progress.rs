//! How far the items of an answer are worked out. A screen draws what is there at once and asks again
//! for the rest.

use serde::{Deserialize, Serialize};

use crate::plan::{ItemQuestion, Plan};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
#[cfg_attr(test, derive(ts_rs::TS))]
pub enum Progress {
    /// What the champion usually buys or, in a match, the last recommendation.
    #[default]
    Quick,
    /// Worked out for the question.
    Items,
    /// With what each item is there for.
    Whole,
}

/// The screens that ask before a match: each waits for its own latest question only.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
#[cfg_attr(test, derive(ts_rs::TS))]
pub enum Asker {
    Page,
    Draft,
    /// The window about one champion of the draft.
    Details,
}

impl Asker {
    pub const COUNT: usize = 3;
}

impl Progress {
    /// Without a plan there is nothing more to wait for.
    pub fn of(plan: Option<&Plan>) -> Progress {
        match plan {
            Some(plan) if !plan.settled => Progress::Quick,
            Some(plan) if !plan.reasoned => Progress::Items,
            _ => Progress::Whole,
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq, Serialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
pub struct Worked {
    pub progress: Progress,
    /// The question the items answer, whole: with the same database it can be asked again.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[cfg_attr(test, ts(optional))]
    pub question: Option<ItemQuestion>,
}
