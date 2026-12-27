//! What is counted on attacks and hits, and what the count sets off.

macro_rules! counts {
    ([$next:ident $($later:ident)*] $($before:tt)*) => {
        $next! {
            [$($later)*] $($before)*
            /// Every `every`th of `counted` on a target also deals `hits`; each one before it deals
            /// `per_stack` once for every one already counted.
            EveryNth {
                counted: Vec<Trigger>,
                every: u8,
                hits: Vec<Hit>,
                per_stack: Vec<Hit>,
                controls: Vec<Control>,
                /// The champion's, when it sets off.
                #[serde(default, skip_serializing_if = "Vec::is_empty")]
                boosts: Vec<Boost>,
                /// How many of `counted` one attack is, where it lands more than once.
                #[serde(default, skip_serializing_if = "Option::is_none")]
                per_attack: Option<u8>,
                /// Seconds before the same target is counted again.
                #[serde(default, skip_serializing_if = "Option::is_none")]
                target_wait: Option<Formula>,
                /// An attack is one in so many of the count: a charged one every so often leaves its mark.
                #[serde(default, skip_serializing_if = "Option::is_none")]
                attack_in: Option<u8>,
            },
            /// `counted` leave stacks on the target, each dealing `while_held`. Casting `release` spends
            /// them all: `first` once there is one stack, `each` for every stack after it.
            Stored {
                counted: Vec<Trigger>,
                release: Option<Slot>,
                max: Option<u16>,
                /// None where the game's files give no time.
                seconds: Option<f64>,
                while_held: Vec<Hit>,
                first: Vec<Hit>,
                each: Vec<Hit>,
                /// The champion's while `max` stacks are reached.
                at_max: Vec<Boost>,
                /// Each stack after the first deals only this share (0..1) of `while_held`.
                #[serde(default, skip_serializing_if = "Option::is_none")]
                further: Option<f64>,
            },
            /// Each of `counted` adds `boosts` once more, up to `max` times, for `seconds`.
            Stacking {
                counted: Vec<Trigger>,
                max: u16,
                seconds: f64,
                boosts: Vec<Boost>,
                /// A cast of that key adds one more when it goes towards an enemy champion.
                #[serde(default, skip_serializing_if = "Option::is_none")]
                toward: Option<Slot>,
            },
            /// After every `every` of `counted`, the next basic ability also does what it only does on a
            /// condition: its empowered version.
            Empower { counted: Vec<Trigger>, every: u8 },
            /// While the champion holds `max` stacks of `counted`, each new one keeping them for
            /// `seconds`, its attacks also deal `hits`.
            AtMaxStacks {
                counted: Vec<Trigger>,
                max: u16,
                seconds: f64,
                hits: Vec<Hit>,
                /// The bonuses of the `Stacking` of the same stacks count so many times over.
                #[serde(default, skip_serializing_if = "Option::is_none")]
                times: Option<f64>,
            },
            /// `counted` leave stacks on the target, kept for `seconds`; a trigger listed twice leaves
            /// two. One of `on` that lands with `needs` of them there spends them and also does this.
            Primed {
                counted: Vec<Trigger>,
                needs: u8,
                seconds: Option<f64>,
                on: Vec<Trigger>,
                #[serde(default, skip_serializing_if = "Vec::is_empty")]
                hits: Vec<Hit>,
                #[serde(default, skip_serializing_if = "Vec::is_empty")]
                controls: Vec<Control>,
            },
            /// Each of `counted` makes every later attack deal `hits` once more, up to `max` times over,
            /// for `seconds` (None: to the end of the fight).
            Building {
                counted: Vec<Trigger>,
                max: Option<u16>,
                seconds: Option<f64>,
                hits: Vec<Hit>,
            },
            /// For `seconds` after a cast of `slot`, the champion's `EveryNth` needs only `every`.
            CountsSooner {
                slot: Slot,
                seconds: Formula,
                every: u8,
            },
        }
    };
}
pub(super) use counts;
