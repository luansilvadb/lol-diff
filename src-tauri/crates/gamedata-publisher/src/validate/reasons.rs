//! Collects the cases of each rule into one short reason: index.json stays small.

use gamedata::cdn::HeldReason;

/// Cases named in a detail; the others are only counted.
const SHOWN: usize = 5;
const CASE_LENGTH: usize = 160;

#[derive(Default)]
pub struct Reasons(Vec<(&'static str, Vec<String>)>);

// Cases quote downloaded names: no control characters, and not without end.
fn tidy(case: &str) -> String {
    case.chars().map(|c| if c.is_control() { ' ' } else { c }).take(CASE_LENGTH).collect()
}

impl Reasons {
    pub fn add(&mut self, code: &'static str, case: impl AsRef<str>) {
        let case = tidy(case.as_ref());
        match self.0.iter_mut().find(|(known, _)| *known == code) {
            Some((_, cases)) => cases.push(case),
            None => self.0.push((code, vec![case])),
        }
    }

    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    pub fn finish(self) -> Vec<HeldReason> {
        let reason = |(code, cases): (&str, Vec<String>)| {
            let mut detail = cases.iter().take(SHOWN).cloned().collect::<Vec<_>>().join("; ");
            if cases.len() > SHOWN {
                detail = format!("{} cases: {detail}; …", cases.len());
            }
            HeldReason { code: code.to_string(), detail }
        };
        self.0.into_iter().map(reason).collect()
    }
}
