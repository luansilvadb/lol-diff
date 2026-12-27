use gamedata::kit::BoostStat::AttackSpeed;
use gamedata::kit::HitKind::Magic;
use gamedata::kit::Slot::{Q, R, W};
use gamedata::kit::Trigger::{Attack, Cast, Hit};
use gamedata::kit::{Refunded, Target};

use super::super::super::piece::{passes_on, Fix, Gain, Num, Piece, Take};

use Num::{Hundredths, Of, Said};

pub const PIECES: &[Piece] = &[
    Piece::Fix(Fix::AddOnCrit { at: "P", kind: Magic, share: "Calc_Damage_Amp" }),
    Piece::Fix(Fix::PerAttack("Q", "Calc_Passive_Damage")),
    // An attack on a champion gives two of the stacks it costs.
    Piece::Charged {
        slot: Q,
        counted: &[Attack, Attack],
        count: Of("Q", "Resource_Max"),
        seconds: Some(Of("Q", "Resource_Duration")),
    },
    Piece::During {
        slot: Q,
        seconds: Some(Of("Q", "Buff_Duration")),
        on: &[Attack],
        hits: &[Take("Q", "Calc_Damage")],
        controls: &[],
        gains: &[],
        states: &[],
        cooldown_less: None,
    },
    Piece::Fix(Fix::CertainBoost("Q", AttackSpeed)),
    Piece::Fix(Fix::Every("W", "Calc_Damage_Per_Second", Said(1), Some(Of("W", "Linger_Duration")))),
    // In place of the bead during the ultimate, whose rank sets it; so is the dash.
    Piece::Fix(Fix::ByUltimate { at: "W", hit: "Calc_RW_Damage", value: "Calc_RW_Damage" }),
    Piece::Fix(Fix::OnlyMore { at: "W", of: "Calc_RW_Damage", over: "Calc_Damage_Initial" }),
    Piece::Fix(Fix::OnlyMore { at: "W", of: "Calc_RW_Damage", over: "Calc_Damage_Per_Second" }),
    Piece::During {
        slot: R,
        seconds: Some(Of("R", "Buff_Duration")),
        on: &[Hit(W)],
        hits: &[Take("W", "Calc_RW_Damage")],
        controls: &[],
        gains: &[],
        states: &[],
        cooldown_less: None,
    },
    // Becoming the other self readies both keys.
    Piece::Fix(Fix::Refund {
        at: "W",
        on: Cast(R),
        what: Refunded::Itself,
        seconds: None,
        share: Some("spell.YunaraR:RW_CDR*100"),
    }),
    Piece::Fix(Fix::Renewed("E", Cast(R))),
    // The ultimate also keeps the Q on, which by itself is off for the four attacks that fill it: two
    // fifths of the time are left to add.
    Piece::Fix(Fix::Boost(
        Gain { at: "R", stat: AttackSpeed, value: "spell.YunaraQ:Attack_Speed*40", less: None },
        Some(Of("R", "Buff_Duration")),
    )),
    Piece::Fix(Fix::AddPartOf {
        at: "R",
        of: Take("Q", "Calc_Damage"),
        share: None,
        count: Hundredths(40),
        kind: None,
    }),
    Piece::During {
        slot: R,
        seconds: Some(Of("R", "Buff_Duration")),
        on: &[Attack],
        hits: &[Take("R", "Calc_Damage")],
        controls: &[],
        gains: &[],
        states: &[],
        cooldown_less: None,
    },
    Piece::Fix(Fix::DropDash("E")),
    // The records time the animation: none of them makes the champion stop.
    Piece::Fix(Fix::NoCast(&["E"])),
    // The records of the key itself give it no time.
    Piece::Fix(Fix::CastTime("W", Of("W", "Cast_Time_Base"))),
    // Meanwhile her attacks spread to those near the target.
    passes_on(&[Hit(Q)], Target::Area, &[Take("Q", "Calc_Damage_Spread")]),
    Piece::Fix(Fix::AddPartOf {
        at: "R",
        of: Take("Q", "Calc_Damage_Spread"),
        share: None,
        count: Hundredths(40),
        kind: None,
    }),
    Piece::Fix(Fix::PerAttack("R", "Calc_Damage_Spread")),
    passes_on(&[Hit(R)], Target::Area, &[Take("R", "Calc_Damage_Spread")]),
];
