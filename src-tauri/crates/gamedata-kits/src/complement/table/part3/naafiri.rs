use gamedata::kit::HitKind::Physical;
use gamedata::kit::Refunded;
use gamedata::kit::Slot::{R, W};
use gamedata::kit::Trigger::{Attack, Cast, Takedown};
use gamedata::kit::When::Always;

use super::super::super::piece::{Fix, Goes, Num, Piece, Take};

use Num::{Channel, Of, Said, Wait};

pub const PIECES: &[Piece] = &[
    // The packmates strike about as fast as Naafiri: every attack of hers is one of each. They have 80
    // to 300 health and take double from melee, and the next one comes in 10 to 30 seconds, less 4
    // for each ability that lands: seven in ten are alive through an average fight.
    Piece::Fix(Fix::Times("P", "PackmateTotalDamage", "PackmateCap*0.7")),
    // After a cast, one more powerful strike of each: only what it adds.
    Piece::Fix(Fix::Add(
        "P",
        Physical,
        "FrenzyDamageTooltipOnly*PackmateCap*0.7+PackmateTotalDamage*PackmateCap*-0.7",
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
    Piece::Fix(Fix::Times("R", "PackmateDamage", "spell.NaafiriP:PackmateCap*0.7")),
    Piece::Extends { slot: W, on: &[Cast(R)], seconds: ("R", "WRefreshOnCast") },
    // She stands still to single the enemy out, and only then leaps.
    Piece::Fix(Fix::CastTime("R", Channel("R"))),
    // Only the second cast, which a takedown opens, shields.
    Piece::Fix(Fix::Renewed("R", Takedown)),
    Piece::OnCooldown { counted: &[Takedown], cooldown: Wait("NaafiriW"), hits: &[Take("R", "ShieldTotal")] },
    Piece::Goes(Goes::Width("Q", Of("Q", "150"))),
];
