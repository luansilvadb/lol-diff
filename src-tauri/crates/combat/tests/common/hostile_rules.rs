//! The rules of a hostile fighter.

use combat::{Filter, Rule};

use super::hostile::Hostile;

impl Hostile {
    pub fn rule(&mut self) -> Rule {
        let (share, below) = (self.number(0.2), self.number(0.3));
        let (abilities, ability) = (self.mask(), self.small());
        let amount = self.formula(200.0);
        let some = [
            Rule::Haste {
                abilities,
                haste: self.number(6.0),
            },
            Rule::Tempo {
                abilities,
                per_bonus: share,
                at_most: below,
            },
            Rule::Empower {
                share,
                of: Filter::Crits,
            },
            Rule::OnHitAgain { share },
            Rule::Block {
                flat: amount.clone(),
                at_most: below,
            },
            Rule::Defer {
                share,
                seconds: self.number(3.0),
            },
            Rule::Redirect {
                share,
                of: self.pick(),
                within: self.number(2000.0),
            },
            Rule::AllyVamp {
                share,
                of: self.pick(),
                within: self.number(2000.0),
            },
            Rule::Overheal { cap: amount },
            Rule::ComesCounted {
                counted: self.counted(),
                already: self.number(3.0),
            },
            Rule::CountsTimes {
                ability,
                times: self.number(3.0),
            },
            Rule::AttacksCount {
                counted: self.counted(),
                share: self.number(1.0),
            },
        ];
        let which = self.rng.below(some.len());
        some.into_iter()
            .nth(which)
            .unwrap_or(Rule::OnHitAgain { share })
    }
}
