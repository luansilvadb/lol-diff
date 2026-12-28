use gamedata::kit::BoostStat::{Armor, FlatMoveSpeed, HealingReceived, MagicResist};
use gamedata::kit::ControlKind::{KnockBack, Root};
use gamedata::kit::HitKind::Heal;
use gamedata::kit::Slot::{E, Q, R, W};
use gamedata::kit::Trigger::{Cast, Hit};
use gamedata::kit::When::Always;

use super::super::super::piece::{restore, Fix, Gain, Goes, Num, Piece, Restore};

use Num::{Hundredths, Of, Said};

pub const PIECES: &[Piece] = &[
    // The trail is a toggle: its records hold an animation.
    Piece::Fix(Fix::NoCast(&["Q", "R"])),
    Piece::Fix(Fix::AddControl("E", KnockBack, Hundredths(67))),
    // One figure for every stat, and as much health for each five seconds.
    Piece::Fix(Fix::Boost(Gain { at: "R", stat: Armor, value: "StatAmount", less: None }, Some(Of("R", "Duration")))),
    Piece::Fix(Fix::Boost(
        Gain { at: "R", stat: MagicResist, value: "StatAmount", less: None },
        Some(Of("R", "Duration")),
    )),
    Piece::Fix(Fix::Boost(
        Gain { at: "R", stat: FlatMoveSpeed, value: "StatAmount", less: None },
        Some(Of("R", "Duration")),
    )),
    Piece::Fix(Fix::Add("R", Heal, "StatAmount*5", Always)),
    Piece::Fix(Fix::Over("R", "StatAmount", Of("R", "Duration"))),
    // Only whoever he throws onto his glue.
    Piece::Primed {
        counted: &[Hit(W)],
        needs: Said(1),
        seconds: Some(Of("W", "WDuration")),
        on: &[Hit(E)],
        hits: &[],
        controls: &[("E", Root)],
    },
    Piece::Fix(Fix::Ground("W", Said(0))),
    Piece::Goes(Goes::Shared("Q", "Poisoned")),
    // While the potion lasts, the poison cuts the healing of whoever carries it.
    Piece::WeakenWith {
        slot: Q,
        with: R,
        seconds: Of("Q", "PoisonDuration+spell.InsanityPotion:GrievousDuration"),
        takes: &[Gain { at: "R", stat: HealingReceived, value: "GrievousAmount*100", less: None }],
    },
    // As much mana as health over the potion.
    Piece::Restores(Restore { over: Of("R", "Duration"), ..restore(R, &[Cast(R)], "StatAmount*5") }),
];
