//! Collects the cases of each rule into one short reason: index.json stays small.

use gamedata::cdn::HeldReason;

use crate::problems::Problems;

/// Cases named in a detail; the others are only counted.
const SHOWN: usize = 5;
const CASE_LENGTH: usize = 160;

#[derive(Default)]
pub struct Reasons {
    cases: Vec<(&'static str, Vec<String>)>,
    problems: Problems,
}

// Cases quote downloaded names: no control characters, and not without end.
fn tidy(case: &str) -> String {
    case.chars().map(|c| if c.is_control() { ' ' } else { c }).take(CASE_LENGTH).collect()
}

impl Reasons {
    /// `subject` is what the case is about, without its values; `case` is what a person reads.
    pub fn add(&mut self, code: &'static str, subject: impl AsRef<str>, case: impl AsRef<str>) {
        self.problems.add(code, subject.as_ref());
        let case = tidy(case.as_ref());
        match self.cases.iter_mut().find(|(known, _)| *known == code) {
            Some((_, cases)) => cases.push(case),
            None => self.cases.push((code, vec![case])),
        }
    }

    pub fn is_empty(&self) -> bool {
        self.cases.is_empty()
    }

    pub fn problems(&self) -> Problems {
        self.problems.clone()
    }

    pub fn finish(self) -> Vec<HeldReason> {
        let reason = |(code, cases): (&str, Vec<String>)| {
            let mut detail = cases.iter().take(SHOWN).cloned().collect::<Vec<_>>().join("; ");
            if cases.len() > SHOWN {
                detail = format!("{} cases: {detail}; …", cases.len());
            }
            HeldReason { code: code.to_string(), detail }
        };
        self.cases.into_iter().map(reason).collect()
    }
}
