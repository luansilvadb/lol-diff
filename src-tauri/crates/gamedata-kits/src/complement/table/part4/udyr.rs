use gamedata::kit::BoostStat::{AttackSpeed, LifeSteal};
use gamedata::kit::ControlKind::Slow;
use gamedata::kit::HitKind::{Heal, Physical};
use gamedata::kit::Leaning::{Attack, Health, Magic};
use gamedata::kit::Slot::{Q, R, W};
use gamedata::kit::Stat::Health as MaxHealth;
use gamedata::kit::When::Always;

use super::super::super::piece::{Fix, Gain, Num, Piece, Take};

use Num::{Of, Said};

// Awakened, a figure takes the place of the plain one: only what is past it is added.
const CLAW: &str = "Q2TotalOnHitHPDamage+MaxHPOnHit1*-1";
const CLAWED: &str = "Q2TotalOnHitHPDamage+MaxHPOnHit1";
const BITE: &str = "LifeOnHitAwakened+LifeOnHit*-1";
const BITTEN: &str = "LifeOnHitAwakened+LifeOnHit";

pub const PIECES: &[Piece] = &[
    Piece::Fix(Fix::Empowers("P", Said(2), Some(Of("P", "AttackSpeedDuration")))),
    // The lightning strikes with each of the two attacks of an awakened claw.
    Piece::Fix(Fix::Count("Q", "EmpoweredLightningBonusMax", Said(2))),
    // One stance at a time comes awakened: the claw for who hits, the storm for who casts and the
    // shell for who only stands in the way.
    Piece::Fix(Fix::AddShareOf { at: "Q", kind: Physical, value: CLAW, of: MaxHealth, target: true }),
    Piece::Fix(Fix::Count("Q", CLAWED, Said(2))),
    Piece::Fix(Fix::Explained("Q", "Physical Q2TotalOnHitHPDamage")),
    Piece::Awakens {
        leaning: Attack,
        slot: Q,
        cooldown: ("P", "UltCD"),
        hits: &[Take("Q", "EmpoweredLightningBonusMax"), Take("Q", CLAWED)],
        gains: &[Gain { at: "Q", stat: AttackSpeed, value: "EmpoweredTotalAS", less: Some("AttackSpeedBase*100") }],
    },
    Piece::Fix(Fix::When("R", "PercentHPBlast", Always)),
    Piece::Awakens {
        leaning: Magic,
        slot: R,
        cooldown: ("P", "UltCD"),
        hits: &[Take("R", "PercentHPBlast")],
        gains: &[],
    },
    Piece::Fix(Fix::When("W", "RecastShield", Always)),
    Piece::Fix(Fix::When("W", "RecastHeal", Always)),
    Piece::Fix(Fix::Add("W", Heal, BITE, Always)),
    Piece::Fix(Fix::Count("W", BITTEN, Said(2))),
    Piece::Awakens {
        leaning: Health,
        slot: W,
        cooldown: ("P", "UltCD"),
        hits: &[Take("W", "RecastShield"), Take("W", "RecastHeal"), Take("W", BITTEN)],
        // The awakened attacks steal twice as much for as long as the key lasts: the key already
        // gives the plain share, so this is only what is past it.
        gains: &[Gain { at: "W", stat: LifeSteal, value: "LifeSteal*100", less: None }],
    },
    // For as long as the storm is on them.
    Piece::Fix(Fix::Lasts("R", Slow, Of("R", "BuffDuration"))),
    // The longer reach of an attack.
    Piece::Fix(Fix::DropDash("E")),
    // The records time the animation: none of them makes the champion stop.
    Piece::Fix(Fix::NoCast(&["Q", "W", "E"])),
];
