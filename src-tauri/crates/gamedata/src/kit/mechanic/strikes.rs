//! What else an attack or a hit deals, and when.

macro_rules! strikes {
    ([$next:ident $($later:ident)*] $($before:tt)*) => {
        $next! {
            [$($later)*] $($before)*
            /// A thrown weapon: the attack it empowers sends it up, and catching it arms the next one.
            Boomerang {
                slot: Slot,
                held: u8,
                flight_seconds: f64,
            },
            /// Within `seconds` of a cast, the next attack also deals `hits`.
            AfterCast {
                seconds: Option<f64>,
                hits: Vec<Hit>,
                controls: Vec<Control>,
            },
            /// `applied` mark the target; `spent` on a marked one also deals `hits`.
            Mark {
                applied: Vec<Trigger>,
                spent: Vec<Trigger>,
                seconds: Option<f64>,
                hits: Vec<Hit>,
                controls: Vec<Control>,
            },
            /// While `slot` lasts it fires `per_second` shots of its own hits, applying this share of
            /// on-hit effects, instead of the champion's attacks when `replaces_attacks`.
            RapidFire {
                slot: Slot,
                per_second: f64,
                seconds: f64,
                on_hit_share: f64,
                replaces_attacks: bool,
                /// The shots of the whole channel, when they grow with the champion's stats.
                #[serde(default, skip_serializing_if = "Option::is_none")]
                total: Option<Formula>,
            },
            /// Up to `max` units of `slot` strike with `hits`, in place of the champion's attacks when
            /// `replaces_attacks`, beside them otherwise. Each one strikes every `interval` seconds.
            Proxy {
                slot: Slot,
                max: u8,
                seconds: Option<f64>,
                hits: Vec<Hit>,
                replaces_attacks: bool,
                #[serde(default, skip_serializing_if = "Option::is_none")]
                interval: Option<f64>,
                /// Each unit after the first deals only this share (0..1) to the same target.
                #[serde(default, skip_serializing_if = "Option::is_none")]
                further: Option<f64>,
                /// The share of on-hit effects a strike applies; None: all of them where `hits` say so.
                #[serde(default, skip_serializing_if = "Option::is_none")]
                on_hit_share: Option<f64>,
            },
            /// The attacks come in a magazine; the last shot also deals `last`.
            Magazine {
                shots: u8,
                reload_seconds: Option<f64>,
                last: Vec<Hit>,
            },
            /// While what `slot` placed lasts, casting one of `copied` also deals `hits` from there.
            Echo {
                slot: Slot,
                copied: Vec<Slot>,
                seconds: f64,
                hits: Vec<Hit>,
            },
            /// `seconds` after `slot` lands on somebody, these come too: a chain that ends, ground that
            /// goes off a second time. Whoever has gone farther than `within` by then escapes them.
            Later {
                slot: Slot,
                seconds: f64,
                #[serde(default, skip_serializing_if = "Option::is_none")]
                within: Option<f64>,
                #[serde(default, skip_serializing_if = "Vec::is_empty")]
                hits: Vec<Hit>,
                #[serde(default, skip_serializing_if = "Vec::is_empty")]
                controls: Vec<Control>,
            },
            /// Attacks deal these in place of the plain attack.
            AttackIs { hits: Vec<Hit> },
            /// At most once per `cooldown` seconds, one of `counted` also deals `hits`.
            OnCooldown {
                counted: Vec<Trigger>,
                cooldown: Formula,
                hits: Vec<Hit>,
                #[serde(default, skip_serializing_if = "Vec::is_empty")]
                controls: Vec<Control>,
            },
            /// While `slot` is off cooldown, attacks also deal `hits`.
            WhileReady { slot: Slot, hits: Vec<Hit> },
            /// Each attack also deals between `least` and `most`, growing evenly with the time since the
            /// one before, for `seconds` until it is all there.
            BuildsUp {
                seconds: f64,
                least: Vec<Hit>,
                most: Vec<Hit>,
            },
            /// The champion holds `count` of these, each with its own `cooldown`; one of `counted` sets
            /// off a single one.
            EachOnCooldown {
                count: u8,
                counted: Vec<Trigger>,
                cooldown: Formula,
                hits: Vec<Hit>,
            },
            /// Every `every`th attack deals `share` (0..1) of its damage as `kind` instead.
            SplitsAttack {
                every: u8,
                share: Formula,
                kind: HitKind,
            },
            /// The hit named `hit` of `slot` applies on-hit effects `share` times over in all (0.3 for one
            /// at 30%), not once in full.
            OnHitShare {
                slot: Slot,
                hit: String,
                share: Formula,
            },
            /// What `on` does goes on to the enemies beside the one it lands on, every `every`th time and
            /// once per `cooldown` seconds at most: as many as what is aimed like `over` gets to take
            /// `hits` too, and `controls` hold them.
            Spreads {
                on: Vec<Trigger>,
                every: u8,
                #[serde(default, skip_serializing_if = "Option::is_none")]
                cooldown: Option<Formula>,
                over: Target,
                /// Only once the count of the match by that name is this high.
                #[serde(default, skip_serializing_if = "Option::is_none")]
                from: Option<(String, u16)>,
                #[serde(default, skip_serializing_if = "Vec::is_empty")]
                hits: Vec<Hit>,
                #[serde(default, skip_serializing_if = "Vec::is_empty")]
                controls: Vec<Control>,
            },
            /// `on` also deals `hits` to an enemy with nobody of its own within `within`.
            OnLone {
                on: Vec<Trigger>,
                within: f64,
                hits: Vec<Hit>,
            },
            /// Of the damage of one kind the champion deals, `share` is dealt again as `kind`.
            DealtAgain {
                of: HitKind,
                share: Formula,
                kind: HitKind,
            },
        }
    };
}
pub(super) use strikes;
