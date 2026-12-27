use gamedata::kit::BoostStat::MoveSpeed;
use gamedata::kit::HitKind::{Magic, Physical};
use gamedata::kit::Slot::{E, Q, W};
use gamedata::kit::Stat::{AbilityPower, AttackDamage, AttackSpeed};
use gamedata::kit::StateKind::Invisible;
use gamedata::kit::Target;
use gamedata::kit::Trigger::{Attack, Hit};
use gamedata::kit::When::{Always, AtBest};

use super::super::super::piece::{passes_on, Fix, Num, Piece, Take};

use Num::{Of, Past, Percent, Reach, Said};

pub const PIECES: &[Piece] = &[
    // The tooltip adds up what every attack deals and what each stack already there adds.
    Piece::Fix(Fix::Drop("P", "PBaseDamage")),
    Piece::Fix(Fix::Add("P", Magic, "PBaseDamage", Always)),
    Piece::Fix(Fix::PerAttack("P", "PBaseDamage")),
    Piece::Fix(Fix::Add("P", Magic, "PCurrentPerStackDamage", Always)),
    // The seeker leaves two at once.
    Piece::EveryNth {
        counted: &[Attack, Hit(W), Hit(W)],
        every: Past("P", "PMaxStacks"),
        hits: &[Take("P", "PExecutePercentage")],
        per_stack: &[Take("P", "PCurrentPerStackDamage")],
        controls: &[],
    },
    // What the script shows is how far each stat still is from an evolution.
    Piece::Fix(Fix::Explained("P", "Physical")),
    Piece::Fix(Fix::Explained("Q", "Physical")),
    // One full missile, the other five weaker on the same target.
    Piece::Fix(Fix::Count("Q", "TotalIndividualMissileDamage", Said(1))),
    Piece::Fix(Fix::AddWeaker {
        at: "Q",
        kind: Physical,
        value: "TotalIndividualMissileDamage",
        share: "ExtraHitReduction",
        count: 5,
    }),
    Piece::Fix(Fix::Explained("Q", "damage ExtraHitReduction")),
    Piece::Fix(Fix::NoCast(&["Q", "R"])),
    // She cannot attack while she charges, and only runs then: shorter with attack speed.
    Piece::Fix(Fix::CastTime("E", Of("E", "Effect3Amount"))),
    Piece::Fix(Fix::CastTimeBy("E", "TotalCastTime")),
    Piece::Fix(Fix::BoostWhileCast("E", MoveSpeed)),
    Piece::Fix(Fix::Dash { at: "R", distance: Some(Reach("R")), blink: false }),
    // Twelve missiles on one target, by the name the record gives their sum.
    Piece::Fix(Fix::Add("Q", Physical, "{b2bd0d2f}", AtBest)),
    Piece::Evolves {
        slot: Q,
        stat: AttackDamage,
        bonus: true,
        at: Of("Q", "Effect6Amount"),
        hits: &[Take("Q", "{b2bd0d2f}")],
        states: &[],
        refund: None,
        marks: None,
    },
    Piece::Evolves {
        slot: W,
        stat: AbilityPower,
        bonus: false,
        at: Of("W", "Effect2Amount"),
        hits: &[],
        states: &[],
        refund: Some(("W", "Effect3Amount")),
        // Three marks in place of two once it has evolved.
        marks: Some(("W", "Effect5Amount")),
    },
    Piece::Evolves {
        slot: E,
        stat: AttackSpeed,
        bonus: true,
        at: Percent("E", "Effect6Amount"),
        hits: &[],
        states: &[(Invisible, Some(Of("E", "Effect7Amount")))],
        refund: None,
        marks: None,
    },
    // The missiles split among those around. One of them is a whole one for each enemy and the rest are
    // weaker, whoever they go to: every other enemy turns one weaker missile into a whole one.
    Piece::Fix(Fix::LandsOn(&["Q"], Target::Single)),
    Piece::Fix(Fix::AddPartOf {
        at: "Q",
        of: Take("Q", "TotalIndividualMissileDamage"),
        share: Some("1+ExtraHitReduction*-1"),
        count: Said(1),
        kind: None,
    }),
    passes_on(&[Hit(Q)], Target::Area, &[Take("Q", "1+ExtraHitReduction")]),
];
