//! Pieces about what changes the champion: forms, stacks of the match, rules of its own.

macro_rules! growth {
    ([$next:ident $($later:ident)*] $($before:tt)*) => {
        $next! {
            [$($later)*] $($before)*
            /// Stacks kept from earlier in the match.
            Counter {
                name: Name,
                /// What the game's formulas call them; the sheet says `name` instead.
                stacks: Option<Name>,
                per: &'static [Trigger],
                max: Option<Num>,
                boosts_of: Option<At>,
                /// Gained once for each stack.
                gains: &'static [Gain],
            },
            /// Left out: the plain rule (chance and damage times 1, nothing from what is past 100%).
            CritRule {
                chance: Option<Num>,
                damage: Option<Num>,
                excess_to_attack_damage: Option<Num>,
                excess_to_life_steal: Option<Num>,
            },
            Trophies {
                share: Num,
                most: u8,
            },
            ChosenForm {
                sturdy: Name,
                deadly: Name,
            },
            Transform {
                slot: Option<Slot>,
                /// The `form` of the abilities the champion uses while transformed.
                forms: &'static [Name],
                seconds: Option<Num>,
                boosts_of: Option<At>,
                gains: &'static [Gain],
                attack_range: Option<Num>,
            },
            Steal {
                slot: Slot,
                stats: &'static [BoostStat],
                /// In percent, as the game shows it.
                share: Num,
                seconds: Option<Num>,
            },
            /// What a count kept through the match unlocks.
            Milestone {
                name: Name,
                at: Num,
                slot: Option<Slot>,
                hits: &'static [Take],
                controls: &'static [(At, ControlKind)],
                boosts_of: Option<At>,
                gains: &'static [Gain],
                charges: Option<Num>,
                /// In percent, as the game shows it.
                execute_below: Option<Num>,
            },
            /// Attacks that never come faster than `cap` a second; what is past it becomes attack damage.
            SpeedCap {
                cap: Num,
                excess_to_attack_damage: Num,
            },
            /// Stacks kept through the match shorten a key's cooldown; `less` in percent.
            QuickerBy {
                slot: Slot,
                name: Name,
                every: Num,
                less: (At, Name),
            },
            KeyHaste {
                by: Slot,
                slot: Slot,
                amount: (At, Name),
            },
            InForm {
                form: Option<Name>,
                hits: &'static [Take],
                controls: &'static [(At, ControlKind)],
                gains: &'static [Gain],
            },
            /// What a key gains once the champion's own stat is high enough.
            Evolves {
                slot: Slot,
                stat: Stat,
                bonus: bool,
                at: Num,
                hits: &'static [Take],
                states: &'static [(StateKind, Option<Num>)],
                /// What landing `slot` gives back of its cooldown, in percent.
                refund: Option<(At, Name)>,
                /// The marks each landing of `slot` leaves once it has evolved.
                marks: Option<(At, Name)>,
            },
        }
    };
}
pub(super) use growth;
