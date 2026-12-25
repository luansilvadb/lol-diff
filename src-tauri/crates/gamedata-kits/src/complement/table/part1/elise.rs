use gamedata::kit::HitKind::Magic;
use gamedata::kit::Slot::R;
use gamedata::kit::Stat::MissingHealth;
use gamedata::kit::When::{Always, IfCondition};

use super::super::super::piece::{Fix, Num, Piece, Take};

use Num::Said;

pub const PIECES: &[Piece] = &[
    Piece::Transform {
        slot: Some(R),
        forms: &["SpiderQ", "SpiderW", "SpiderE"],
        seconds: None,
        boosts_of: None,
        gains: &[],
        attack_range: None,
    },
    // The bite of the spider, which is the form that attacks.
    Piece::Fix(Fix::ByUltimate { at: "P", hit: "PassiveTotalDamage", value: "PassiveTotalDamage" }),
    Piece::Fix(Fix::ByUltimate { at: "P", hit: "PassiveTotalHealing", value: "PassiveTotalHealing" }),
    Piece::Fix(Fix::Add("EliseSpiderQ", Magic, "spell.EliseSpiderQCast:BaseDamage", Always)),
    Piece::Fix(Fix::OnHit("EliseSpiderQ", "BaseDamage")),
    Piece::Fix(Fix::AddShareOf {
        at: "EliseSpiderQ",
        kind: Magic,
        value: "spell.EliseSpiderQCast:MissingHPDamage",
        of: MissingHealth,
        target: true,
    }),
    Piece::Fix(Fix::Explained("EliseSpiderQ", "tooltip")),
    // Coming down on an enemy makes the bite stronger for a while.
    Piece::Fix(Fix::AddPartOf {
        at: "EliseSpiderE",
        of: Take("P", "PassiveTotalDamage"),
        share: Some("spell.EliseSpiderEInitial:PBonusIncrease"),
        count: Said(1),
        kind: None,
    }),
    Piece::Fix(Fix::PerAttack("EliseSpiderE", "PBonusIncrease")),
    Piece::Fix(Fix::When("EliseSpiderE", "PBonusIncrease", IfCondition)),
    // The whole brood as one, for there are more of them with each rank. They bite every second
    // and a half, faster with the W.
    Piece::Fix(Fix::Add("R", Magic, "SpiderlingTotalDamage", Always)),
    Piece::Fix(Fix::ByUltimate {
        at: "R",
        hit: "SpiderlingTotalDamage",
        value: "SpiderlingTotalDamage*BaseSpiderlingsStored",
    }),
    Piece::Proxy {
        slot: R,
        max: Said(1),
        seconds: None,
        interval: Some(Said(1)),
        hits: &[Take("R", "SpiderlingTotalDamage")],
        replaces: false,
    },
    Piece::Fix(Fix::NoCast(&["R"])),
];
