//! What changes the champion: forms, stacks of the match, rules of its own.

macro_rules! growth {
    ([$next:ident $($later:ident)*] $($before:tt)*) => {
        $next! {
            [$($later)*] $($before)*
            /// Stacks the champion keeps from earlier in the match, which formulas name; `boosts` are
            /// gained once for each.
            Counter {
                name: String,
                per: Vec<Trigger>,
                max: Option<u16>,
                boosts: Vec<Boost>,
            },
            /// Critical strikes work differently for this champion: `chance` and `damage` multiply the
            /// chance and the critical multiplier (0: a critical strike deals no more than a plain one).
            /// Each percent of chance past 100% becomes that much attack damage, or that fraction of life
            /// steal.
            CritRule {
                chance: f64,
                damage: f64,
                excess_to_attack_damage: f64,
                excess_to_life_steal: f64,
            },
            /// Partway through a match the champion takes one of two forms for good, whose keys and
            /// passive take the place of the first ones: `sturdy` goes with a build of health, `deadly`
            /// with one without.
            ChosenForm { sturdy: String, deadly: String },
            /// Each enemy champion of `most` taken down for the first time in the match leaves a
            /// trophy, and `n` of them give n x n x `share` more bonus attack damage.
            Trophies { share: f64, most: u8 },
            /// `slot` (None: something that fills up) transforms the champion for `seconds`: its
            /// abilities become those of `forms` (none: they stay), with `boosts`, and `attack_range` added
            /// to its own.
            Transform {
                slot: Option<Slot>,
                forms: Vec<String>,
                seconds: Option<f64>,
                boosts: Vec<Boost>,
                attack_range: Option<f64>,
            },
            /// While `slot` lasts the target loses `share` (0..1) of each of `stats`, and the champion
            /// gains it.
            Steal {
                slot: Slot,
                stats: Vec<BoostStat>,
                share: f64,
                seconds: Option<f64>,
            },
            /// Once the `Counter` of that name reaches `at`, `slot` (None: the champion) also has this,
            /// for the rest of the match. A hit `AtBest` replaces the key's own of its kind.
            Milestone {
                name: String,
                at: u16,
                slot: Option<Slot>,
                #[serde(default, skip_serializing_if = "Vec::is_empty")]
                hits: Vec<Hit>,
                #[serde(default, skip_serializing_if = "Vec::is_empty")]
                controls: Vec<Control>,
                #[serde(default, skip_serializing_if = "Vec::is_empty")]
                boosts: Vec<Boost>,
                /// The uses `slot` can now store.
                #[serde(default, skip_serializing_if = "Option::is_none")]
                charges: Option<u8>,
                /// A target left below this share of its health dies to `slot`.
                #[serde(default, skip_serializing_if = "Option::is_none")]
                execute_below: Option<f64>,
            },
            /// The champion never attacks more than `cap` times a second; each percent of bonus attack
            /// speed past it becomes `excess_to_attack_damage` attack damage.
            SpeedCap {
                cap: f64,
                excess_to_attack_damage: f64,
            },
            /// Every `every` stacks of the `Counter` of that name take `less` (0..1) off the cooldown
            /// `slot` still has.
            QuickerBy {
                slot: Slot,
                name: String,
                every: u16,
                less: Formula,
            },
            /// `slot` alone has this much more ability haste, by the rank of `by`.
            KeyHaste {
                by: Slot,
                slot: Slot,
                amount: Formula,
            },
            /// While the champion is in `form` (the one of an ability; None: the first), attacks also do
            /// this.
            InForm {
                form: Option<String>,
                hits: Vec<Hit>,
                #[serde(default, skip_serializing_if = "Vec::is_empty")]
                controls: Vec<Control>,
                #[serde(default, skip_serializing_if = "Vec::is_empty")]
                boosts: Vec<Boost>,
            },
            /// Once the champion's own `stat` reaches `at`, `slot` also has this for as long as it holds.
            /// A hit `AtBest` replaces the key's own of its kind.
            Evolves {
                slot: Slot,
                stat: StatRef,
                at: f64,
                #[serde(default, skip_serializing_if = "Vec::is_empty")]
                hits: Vec<Hit>,
                #[serde(default, skip_serializing_if = "Vec::is_empty")]
                states: Vec<State>,
                #[serde(default, skip_serializing_if = "Vec::is_empty")]
                refunds: Vec<CooldownRefund>,
                /// The marks each landing of the key leaves on its target once it has this, in place of
                /// those of the sheet's counts.
                #[serde(default, skip_serializing_if = "Option::is_none")]
                marks: Option<u8>,
            },
        }
    };
}
pub(super) use growth;
