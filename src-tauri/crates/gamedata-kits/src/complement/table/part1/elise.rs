use gamedata::kit::BoostStat::FlatMoveSpeed;
use gamedata::kit::HitKind::Magic;
use gamedata::kit::Slot::{E, R};
use gamedata::kit::Stat::MissingHealth;
use gamedata::kit::Trigger::Attack;
use gamedata::kit::When::{Always, IfCondition};

use super::super::super::piece::{Fix, Gain, Name, Num, Piece, Take};

use Num::{Of, Said};

const fn while_a_spider(bite: Name) -> Piece {
    Piece::Fix(Fix::AddPartOf { at: "R", of: Take("P", bite), share: None, count: Said(1), kind: None })
}

pub const PIECES: &[Piece] = &[
    Piece::Transform {
        slot: Some(R),
        forms: &["SpiderQ", "SpiderW", "SpiderE"],
        seconds: None,
        boosts_of: None,
        // The spider bites from 125 and walks 25 faster; her record holds only the human's 550.
        gains: &[Gain { at: "R", stat: FlatMoveSpeed, value: "25", less: None }],
        attack_range: Some(Of("R", "-425")),
    },
    // Only the spider bites: it stays on the passive as what a condition gives, and the key that
    // changes her brings it.
    Piece::Fix(Fix::ByUltimate { at: "P", hit: "PassiveTotalDamage", value: "PassiveTotalDamage" }),
    Piece::Fix(Fix::ByUltimate { at: "P", hit: "PassiveTotalHealing", value: "PassiveTotalHealing" }),
    while_a_spider("PassiveTotalDamage"),
    while_a_spider("PassiveTotalHealing"),
    Piece::Fix(Fix::When("P", "PassiveTotalDamage", IfCondition)),
    Piece::Fix(Fix::When("P", "PassiveTotalHealing", IfCondition)),
    Piece::During {
        slot: R,
        seconds: None,
        on: &[Attack],
        hits: &[Take("R", "PassiveTotalDamage"), Take("R", "PassiveTotalHealing")],
        controls: &[],
        gains: &[],
        states: &[],
        cooldown_less: None,
    },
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
    // "Upon descending": the key that gives the bonus is the one that brings her down on the enemy,
    // so it needs no other one before it.
    Piece::Fix(Fix::When("EliseSpiderE", "PBonusIncrease", Always)),
    // It lasts so long only: with no time on it the attacks would keep it for the whole fight.
    Piece::During {
        slot: E,
        seconds: Some(Of("EliseSpiderE", "BuffDuration")),
        on: &[],
        hits: &[],
        controls: &[],
        gains: &[],
        states: &[],
        cooldown_less: None,
    },
    // The whole brood as one, for there are more of them with each rank. Their own record has them
    // bite 0.665 times a second, about once with their levels and the W on half of the time. They
    // have little health and stand beside the target: seven in ten live through an average fight.
    Piece::Fix(Fix::Add("R", Magic, "SpiderlingTotalDamage", Always)),
    Piece::Fix(Fix::ByUltimate {
        at: "R",
        hit: "SpiderlingTotalDamage",
        value: "SpiderlingTotalDamage*BaseSpiderlingsStored*0.7",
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
