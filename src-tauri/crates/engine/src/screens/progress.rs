//! How far what an answer recommends is worked out. A screen draws what is there at once and asks again
//! for the rest.

use serde::{Deserialize, Serialize};

use crate::plan::{ItemQuestion, Plan};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
#[cfg_attr(test, derive(ts_rs::TS))]
pub enum Progress {
    /// What the champion usually brings and buys or, in a match, the last recommendation.
    #[default]
    Quick,
    /// The runes, the spells and the order of the abilities are those of the question. They come
    /// first: before a match they are what has a deadline, and what to buy depends on them.
    Runes,
    /// The items too.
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
            Some(plan) if plan.settled && !plan.reasoned => Progress::Items,
            Some(plan) if !plan.settled && plan.equipped => Progress::Runes,
            Some(plan) if !plan.settled => Progress::Quick,
            _ => Progress::Whole,
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq, Serialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
pub struct Worked {
    pub progress: Progress,
    /// The engine could not work it out: what is recommended here is no more than the table of usual
    /// builds, and not to be shown as an answer. The next question tries again.
    pub failed: bool,
    /// The question the items answer, whole: with the same database it can be asked again.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[cfg_attr(test, ts(optional))]
    pub question: Option<ItemQuestion>,
}

impl Worked {
    /// Without a plan there was nothing to work it out from.
    pub fn of(plan: Option<&Plan>) -> Worked {
        Worked { progress: Progress::of(plan), failed: plan.is_none_or(Plan::is_generic), question: plan.map(Plan::asked) }
    }
}
