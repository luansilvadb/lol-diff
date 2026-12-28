use gamedata::kit::ControlKind::Stun;
use gamedata::kit::Slot::{E, P, R};
use gamedata::kit::Trigger::{AbilityHit, Attack, Cast, Hit};

use super::super::super::piece::{restore, Fix, Num, Piece, Restore, Take};

use Num::{Hundredths, Of, Said};

pub const PIECES: &[Piece] = &[
    // The third mark on a target stuns it. Each bolt of the storm leaves one, and three at most; the
    // charged attack, every fifth one, leaves one too.
    Piece::ChargedMarks {
        counted: &[Attack, AbilityHit, Hit(R), Hit(R)],
        every: Said(3),
        one_in: Said(5),
        controls: &[("P", Stun)],
    },
    // Its critical strikes multiply it by 1.4, not by 2, and by as much less of what items add.
    Piece::Fix(Fix::CritWeight("W", "TotalDamagePassive", Hundredths(40))),
    Piece::EveryNth {
        counted: &[Attack],
        every: Said(5),
        hits: &[Take("W", "TotalDamagePassive")],
        per_stack: &[],
        controls: &[],
    },
    // Six bolts, each a tenth of the first stronger than the one before.
    Piece::Fix(Fix::Ramped { at: "R", value: "PerTickDamageCalculated", step: Some("DamageAmp"), more: 5 }),
    Piece::Fix(Fix::Over("R", "PerTickDamageCalculated", Of("R", "KennenRDuration"))),
    // Once a use, however many the dash goes through.
    Piece::Restores(restore(E, &[Cast(E)], "EnergyRefund")),
    // With the stun, which every third mark brings.
    Piece::Restores(Restore { per_enemy: true, share: Hundredths(33), ..restore(P, &[AbilityHit], "EnergyRestore") }),
];
