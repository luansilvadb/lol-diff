use gamedata::kit::BoostStat::HealingReceived;
use gamedata::kit::Slot::{Q, R, W};
use gamedata::kit::StateKind::AttackReset;
use gamedata::kit::Target;
use gamedata::kit::Trigger::Cast;
use gamedata::kit::When::{Always, Total};

use super::super::super::piece::{Fix, Gain, Num, Piece, Take};

use Num::{Of, Said};

pub const PIECES: &[Piece] = &[
    // Q and W each leave a dagger, and picking it up slashes around her.
    Piece::Fix(Fix::OnHit("P", "TotalDamage")),
    // It has to land first: thrown, it falls behind the target a second later, and as late as the speed
    // of the W is over when it goes straight up.
    Piece::Later {
        slot: Q,
        seconds: Said(1),
        within: Some(Of("P", "DaggerRadius")),
        hits: &[Take("P", "TotalDamage")],
        controls: &[],
    },
    Piece::Later {
        slot: W,
        seconds: Of("W", "MovespeedDuration"),
        within: Some(Of("P", "DaggerRadius")),
        hits: &[Take("P", "TotalDamage")],
        controls: &[],
    },
    // The same pick-up brings the blink back almost whole.
    Piece::Fix(Fix::RefundOfWhole { at: "E", on: Cast(Q), share: "TooltipDaggerReduction" }),
    Piece::Fix(Fix::RefundOfWhole { at: "E", on: Cast(W), share: "TooltipDaggerReduction" }),
    Piece::Fix(Fix::State("E", AttackReset, None)),
    Piece::Fix(Fix::NoCast(&["W"])),
    // The spell the key starts gives no time; the one that blinks does.
    Piece::Fix(Fix::CastTime("E", Num::Cast("KatarinaE"))),
    // Each knife lands by itself; the figures for the whole channel only restate them.
    Piece::Fix(Fix::When("R", "DamageCalc", Always)),
    Piece::Fix(Fix::When("R", "ADDamageCalc", Always)),
    Piece::Fix(Fix::NoOnHit("R", "ADDamageCalc")),
    Piece::Fix(Fix::When("R", "TotalDamageCalc", Total)),
    Piece::Fix(Fix::When("R", "TotalADDamageCalc", Total)),
    Piece::Fix(Fix::Channeled("R")),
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
    // On one enemy, whatever the record is pointed at.
    Piece::Fix(Fix::LandsOn(&["E"], Target::Single)),
    // The blade bounces to those around the first.
    Piece::Fix(Fix::LandsOn(&["Q"], Target::Area)),
];
