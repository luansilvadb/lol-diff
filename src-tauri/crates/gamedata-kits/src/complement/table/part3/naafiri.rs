use gamedata::kit::HitKind::Physical;
use gamedata::kit::Refunded;
use gamedata::kit::Slot::W;
use gamedata::kit::Trigger::{Attack, Takedown};
use gamedata::kit::When::{Always, IfCondition};

use super::super::super::piece::{Fix, Num, Piece, Take};

use Num::{Of, Said};

pub const PIECES: &[Piece] = &[
    // The packmates strike at Naafiri's own attack speed: every attack of hers is one of each.
    Piece::Fix(Fix::Times("P", "PackmateTotalDamage", "PackmateCap")),
    // After a cast, one more powerful strike of each: only what it adds.
    Piece::Fix(Fix::Add(
        "P",
        Physical,
        "FrenzyDamageTooltipOnly*PackmateCap+PackmateTotalDamage*PackmateCap*-1",
        Always,
    )),
    Piece::AfterCast {
        seconds: Some(Of("P", "PackmateFrenzyDuration")),
        hits: &[Take("P", "FrenzyDamageTooltipOnly")],
    },
    Piece::Fix(Fix::Explained("P", "refund CooldownReduceOnKill")),
    Piece::Fix(Fix::AlsoRefund {
        at: "P",
        on: Takedown,
        what: Refunded::Itself,
        seconds: Some("CooldownReduceOnKill"),
        share: None,
    }),
    // The second throw on a bleeding target is the normal use.
    Piece::Fix(Fix::When("Q", "TotalMinDamageSecondCast", Always)),
    Piece::Fix(Fix::When("Q", "TotalHealSecondCast", Always)),
    Piece::Fix(Fix::GrowsTo {
        at: "Q",
        low: "TotalMinDamageSecondCast",
        high: "TotalMaxDamageSecondCast",
        target: true,
        full: Said(1),
    }),
    Piece::Fix(Fix::Add("W", Physical, "spell.NaafiriP:PackmateTotalDamage*PackmatesToAdd", Always)),
    Piece::During {
        slot: W,
        seconds: Some(Of("W", "Duration")),
        on: &[Attack],
        hits: &[Take("W", "PackmateTotalDamage")],
        controls: &[],
        gains: &[],
        states: &[],
        cooldown_less: None,
    },
    // What heals is the pack.
    Piece::Fix(Fix::Explained("E", "healing")),
    Piece::Fix(Fix::Dash { at: "E", distance: Some(Of("E", "DashDistance")), blink: false }),
    Piece::Fix(Fix::Times("R", "PackmateDamage", "spell.NaafiriP:PackmateCap")),
    // Only the second cast, which a takedown opens, shields.
    Piece::Fix(Fix::When("R", "ShieldTotal", IfCondition)),
];
