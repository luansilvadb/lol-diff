//! The lasting effects of a hostile fighter.

use combat::*;

use super::hostile::Hostile;

impl Hostile {
    pub fn effect(&mut self) -> Effect {
        use Effect::*;
        let (seconds, cooldown) = (self.number(3.0), self.number(20.0));
        let (hits, counted, crowd) = (self.strikes(), self.counted(), self.crowd());
        let (below, share) = (self.number(0.3), self.number(0.2));
        let (max, ability, magic_only) = (self.number(6.0), self.small(), self.yes());
        let (each, amount) = (self.bonus(), self.formula(200.0));
        let (applied, spent) = (counted, self.counted());
        let kind = self.kind();
        let some = [
            OnHit {
                kind,
                damage: amount.clone(),
            },
            AfterCast {
                hits: hits.clone(),
                cooldown,
                crowd: crowd.clone(),
            },
            OnCooldown {
                counted,
                cooldown,
                hits: hits.clone(),
            },
            EveryNth {
                counted,
                every: ability,
                per_target: magic_only,
                hits: hits.clone(),
                per_stack: self.strikes(),
                crowd: crowd.clone(),
            },
            Stored {
                counted,
                max: self.mask(),
                release: magic_only.then_some(ability),
                while_held: self.strikes(),
                first: hits.clone(),
                each: self.strikes(),
                at_max: each,
            },
            Mark {
                applied,
                spent,
                seconds,
                hits: hits.clone(),
                crowd,
            },
            Burn {
                applied,
                seconds,
                hits: hits.clone(),
            },
            Stacking {
                per_attack: share,
                per_cast: below,
                per_second: 0.5,
                max,
                each,
            },
            Effect::Stacks(combat::Stacks {
                per_attack: self.number(1.0),
                per_hit: self.number(1.0),
                per_cast: self.number(1.0),
                per_second: self.number(1.0),
                max,
                seconds,
                each,
                at_max: self.bonus(),
            }),
            WhileReady {
                ability,
                hits: hits.clone(),
            },
            Reset {
                by: ability,
                reset: self.small(),
            },
            Magazine {
                shots: ability,
                reload_seconds: seconds,
                last: hits.clone(),
            },
            AttackIs { hits: hits.clone() },
            Armed {
                ability,
                held: self.small(),
                flight_seconds: seconds,
                hits: hits.clone(),
            },
            Proxy {
                ability: magic_only.then_some(ability),
                max: self.small(),
                seconds,
                hits: hits.clone(),
                replaces_attacks: self.yes(),
                interval: self.number(1.0),
                on_hit: share,
            },
            Echo {
                ability,
                copied: self.mask(),
                seconds,
                hits,
            },
            Amplify {
                share,
                when: self.condition(),
            },
            Execute {
                below,
                ability: magic_only.then_some(ability),
            },
            Shred {
                armor: share,
                magic_resist: below,
                max_stacks: max,
                group: None,
            },
            Reduce {
                share,
                against: self.against(),
            },
            Lifeline {
                below,
                shield: amount.clone(),
                heal: self.formula(100.0),
                seconds,
                magic_only,
                cooldown,
            },
            Barrier {
                amount: amount.clone(),
                magic_only,
            },
            SpellShield { cooldown },
            Stasis {
                below,
                seconds,
                cooldown,
            },
            Undying { seconds, cooldown },
            AntiHeal { seconds },
            SlowOnHit { share, seconds },
            Speed { share, seconds },
            Revive {
                health_share: share,
                delay: seconds,
                cooldown,
            },
            Reflect {
                kind,
                damage: amount.clone(),
                anti_heal_seconds: seconds,
            },
            Aura {
                each,
                radius: self.number(800.0),
            },
            Triggered {
                on: self.event(),
                when: vec![self.condition()],
                does: Box::new(self.ability()),
            },
            Rule(combat::Rule::Haste {
                abilities: self.mask(),
                haste: max,
            }),
            Rule(combat::Rule::Tempo {
                abilities: self.mask(),
                per_bonus: share,
                at_most: below,
            }),
            Rule(combat::Rule::Empower {
                share,
                of: Filter::Crits,
            }),
            Rule(combat::Rule::OnHitAgain { share }),
            Rule(combat::Rule::Block {
                flat: amount.clone(),
                at_most: below,
            }),
            Rule(combat::Rule::Defer { share, seconds }),
            Rule(combat::Rule::Redirect {
                share,
                of: self.pick(),
            }),
            Rule(combat::Rule::Overheal { cap: amount }),
        ];
        let which = self.rng.below(some.len());
        some.into_iter().nth(which).unwrap_or(AntiHeal { seconds })
    }
}
