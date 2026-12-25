use gamedata::kit::BoostStat::HealingReceived;
use gamedata::kit::Slot::{Q, R, W};
use gamedata::kit::StateKind::AttackReset;
use gamedata::kit::Trigger::Cast;
use gamedata::kit::When::{Always, Total};

use super::super::super::piece::{every_nth, Fix, Gain, Num, Piece, Take};

use Num::{Hundredths, Of, Said};

pub const PIECES: &[Piece] = &[
    // Q and W each leave a dagger, and picking it up slashes around her.
    Piece::Fix(Fix::OnHit("P", "TotalDamage")),
    every_nth(&[Cast(Q), Cast(W)], Said(1), &[Take("P", "TotalDamage")]),
    // The same pick-up brings the blink back almost whole.
    Piece::Fix(Fix::RefundOfWhole { at: "E", on: Cast(Q), share: "TooltipDaggerReduction" }),
    Piece::Fix(Fix::RefundOfWhole { at: "E", on: Cast(W), share: "TooltipDaggerReduction" }),
    Piece::Fix(Fix::State("E", AttackReset, None)),
    Piece::Fix(Fix::NoCast(&["W"])),
    // The spell the key starts gives no time; the one that blinks does.
    Piece::Fix(Fix::CastTime("E", Hundredths(15))),
    // Each knife lands by itself; the figures for the whole channel only restate them.
    Piece::Fix(Fix::When("R", "DamageCalc", Always)),
    Piece::Fix(Fix::When("R", "ADDamageCalc", Always)),
    Piece::Fix(Fix::NoOnHit("R", "ADDamageCalc")),
    Piece::Fix(Fix::When("R", "TotalDamageCalc", Total)),
    Piece::Fix(Fix::When("R", "TotalADDamageCalc", Total)),
    Piece::RapidFire {
        slot: R,
        per_second: Of("R", "TicksPerSecond"),
        seconds: Of("R", "Duration"),
        on_hit_share: Some(Of("R", "OnHitRatio")),
        replaces: true,
        total: None,
    },
    Piece::Weaken {
        slot: R,
        seconds: Of("R", "GrievousDuration"),
        takes: &[Gain { at: "R", stat: HealingReceived, value: "GrievousAmount*100", less: None }],
    },
];
