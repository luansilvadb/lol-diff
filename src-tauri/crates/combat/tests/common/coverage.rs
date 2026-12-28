//! The proof that nothing is accepted and ignored: a duel rich enough to read every stat, and a
//! check that each field or variant moves its result.

use combat::{
    simulate_tuned, Against, Counted, DamageType, Effect, Fighter, Packet, Scene, Shape, Theft, Tuning,
};

use super::hurt;

use super::dummy::endless;
// Each test binary uses its own subset.
#[allow(unused_imports)]
pub use super::cases::{bruiser, duel, kite, pairs};

pub type Case = (Vec<Fighter>, Vec<Fighter>);

/// Two sides of a comparison, by name: what is being proved to matter, without it and with it.
pub type Proof = (String, Case, Case);

/// Seconds of margin below which a change counts as ignored.
const NOTICED: f64 = 1.0e-3;

/// Compile-time proof that every field of `$ty` has a case: a new field breaks the pattern.
#[macro_export]
macro_rules! fields {
    ($ty:ident: $($field:ident => $case:expr),+ $(,)?) => {{
        #[allow(unused_variables)]
        let $ty { $($field),+ } = $ty::default();
        vec![$((format!("{}.{}", stringify!($ty), stringify!($field)), $case)),+]
    }};
}

/// The same for the variants of an enum: a new variant breaks the match.
#[macro_export]
macro_rules! variants {
    ($ty:ident: $($variant:ident => $case:expr),+ $(,)?) => {{
        #[allow(dead_code)]
        fn exhaustive(value: &$ty) {
            match value { $($ty::$variant { .. } => {}),+ }
        }
        vec![$((format!("{}::{}", stringify!($ty), stringify!($variant)), $case)),+]
    }};
}

#[track_caller]
pub fn all_matter(proofs: &[Proof]) {
    // A fight nobody leaves, or what only shows late would seem ignored.
    all_matter_in(&endless(), proofs);
}

/// `all_matter` for what only means something in fights that people leave or that follow another.
#[track_caller]
pub fn all_matter_in(tuning: &Tuning, proofs: &[Proof]) {
    let margin = |(mine, theirs): &Case| {
        simulate_tuned(Scene::TeamFight, mine, theirs, tuning).map_or(f64::NAN, |o| o.margin)
    };
    let ignored: Vec<&str> = proofs
        .iter()
        .filter(|(_, without, with)| {
            let change = margin(with) - margin(without);
            change.is_nan() || change.abs() <= NOTICED
        })
        .map(|(name, ..)| name.as_str())
        .collect();
    assert!(ignored.is_empty(), "accepted and ignored: {ignored:#?}");
}

/// Critical strikes no bigger than any other attack, in front of one who takes less of them.
pub fn evened() -> Proof {
    let mut cut = duel();
    cut.1[0].effects.push(Effect::Reduce { share: 0.3, against: Against::Criticals });
    mine("even crits", &cut, |f| f.stats.even_crits = true)
}

/// A change to my first fighter of `base`.
pub fn mine(name: &str, base: &Case, change: impl Fn(&mut Fighter)) -> Proof {
    let mut with = base.clone();
    change(&mut with.0[0]);
    (name.to_string(), base.clone(), with)
}

/// The effect given to my first fighter, against the duel without it.
pub fn effect(name: &str, given: Effect) -> Proof {
    mine(name, &duel(), |f| f.effects.push(given.clone()))
}

/// A packet put on my first ability in place of its damage, against that ability doing nothing.
pub fn in_cast(name: &str, base: &Case, given: Packet) -> Proof {
    let mut without = base.clone();
    without.0[0].abilities[0].packets.clear();
    without.0[0].abilities[0].range = 500.0;
    let mut with = without.clone();
    with.0[0].abilities[0].packets.push(given);
    (name.to_string(), without, with)
}

/// What attacks and casts that get both of two enemies set off, once in all or once on each.
pub fn apart() -> Proof {
    let mut shared = pairs();
    // Blows split between the two are one blow on whichever is being hit.
    shared.0[0].abilities[0].shape = combat::Shape::Everyone;
    let mut does = super::dummy::instant_bolt(150.0, 1000.0);
    does.range = 5000.0;
    let on = combat::Event::Counted(Counted::ANY);
    shared.0[0].effects.push(Effect::Triggered { on, when: Vec::new(), does: Box::new(does) });
    mine("per target", &shared, |f| {
        if let Some(Effect::Triggered { does, .. }) = f.effects.last_mut() {
            does.per_target = true;
        }
    })
}

/// The first ability as a copy of the enemy's, against it as itself.
pub fn stolen(base: &Case) -> Proof {
    let mut offered = base.clone();
    let mut theirs = offered.0[0].abilities[0].clone();
    theirs.theft = Theft::Takeable;
    theirs.packets = vec![hurt(DamageType::True, 400.0)];
    offered.1[0].abilities.push(theirs);
    mine("theft", &offered, |f| {
        f.abilities[0].theft = Theft::Hijack {
            per_attack_damage: 0.6,
            per_bonus_attack_damage: 0.4,
        }
    })
}

pub fn attacks_and_casts() -> Counted {
    Counted::ANY
}

pub fn wide() -> Shape {
    Shape::Area { targets: 3.0 }
}
