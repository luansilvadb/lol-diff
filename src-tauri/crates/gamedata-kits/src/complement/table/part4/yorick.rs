use gamedata::kit::BoostStat::MoveSpeed;
use gamedata::kit::HitKind::Physical;
use gamedata::kit::Slot::{P, R};
use gamedata::kit::Trigger::{AbilityHit, Attack};
use gamedata::kit::When::Always;

use super::super::super::piece::{Fix, Goes, Num, Piece, Take};

use Num::{Hundredths, Of, Said};

pub const PIECES: &[Piece] = &[
    // The health and the attack damage of the Mist Walkers, not his.
    Piece::Fix(Fix::Drop("P", "YorickPassiveGhoulHealth")),
    Piece::Fix(Fix::DropBoosts("P")),
    Piece::Fix(Fix::Add("P", Physical, "YorickPassiveGhoulDamage", Always)),
    // They attack 0.5 times a second at first and up to 0.9 later. He starts most fights with one or two
    // of the four, raises more meanwhile, and any blow to an area kills them: two on average.
    Piece::Proxy {
        slot: P,
        max: Of("P", "YorickPassiveGhoulMax*0.5"),
        seconds: None,
        interval: Some(Hundredths(150)),
        hits: &[Take("P", "YorickPassiveGhoulDamage")],
        replaces: false,
    },
    // The files give the call of the Maiden no time, and the wall one it does not take.
    Piece::Fix(Fix::DefaultCast(&["R"])),
    Piece::Fix(Fix::NoCast(&["W"])),
    // How many attacks the wall takes.
    Piece::Fix(Fix::Drop("W", "WallHealthTooltip")),
    Piece::Fix(Fix::Shred {
        at: "E",
        armor: Some("ArmorShred*100"),
        magic_resist: None,
        percent: true,
        seconds: Of("E", "MarkDuration"),
    }),
    // Towards the one he marked.
    Piece::Fix(Fix::BoostLasts("E", MoveSpeed, Of("E", "MarkDuration"))),
    // The Maiden's own health.
    Piece::Fix(Fix::Drop("R", "YorickBigGhoulHealth")),
    Piece::Proxy {
        slot: R,
        max: Said(1),
        seconds: None,
        interval: Some(Said(1)),
        hits: &[Take("R", "YorickBigGhoulDamage")],
        replaces: false,
    },
    // While she lives, on the target she attacks.
    Piece::During {
        slot: R,
        seconds: None,
        on: &[Attack, AbilityHit],
        hits: &[Take("R", "RMarkDamagePercent")],
        controls: &[],
        gains: &[],
        states: &[],
        cooldown_less: None,
    },
    // The Maiden brings Mist Walkers of her own: half of them, as above, live to attack.
    Piece::Proxy {
        slot: R,
        max: Of("R", "RGhoulNumbers*0.5"),
        seconds: None,
        interval: Some(Hundredths(150)),
        hits: &[Take("P", "YorickPassiveGhoulDamage")],
        replaces: false,
    },
    // He sends it at an enemy, and runs at whoever it hit.
    Piece::Fix(Fix::CertainBoost("E", MoveSpeed)),
    Piece::Goes(Goes::Width("E", Num::Width("YorickEMissile"))),
];
