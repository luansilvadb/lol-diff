use gamedata::kit::BoostStat::MoveSpeed;
use gamedata::kit::Slot::{Q, R, W};
use gamedata::kit::Target;
use gamedata::kit::Trigger::{Attack, Hit, Takedown};

use super::super::super::piece::{spreads, Fix, Goes, Num, Piece, Take};

use Num::{Of, Said};

pub const PIECES: &[Piece] = &[
    // By taking over a dead enemy, whose keys no sheet of his can hold. What is his own is the heal, the
    // speed while he is one, and an ultimate that is ready again.
    Piece::OnCooldown { counted: &[Takedown], cooldown: Said(1), hits: &[Take("P", "PercentHealthHeal")] },
    Piece::Fix(Fix::Renewed("R", Takedown)),
    Piece::Fix(Fix::DefaultCast(&["R"])),
    Piece::Fix(Fix::ConditionalBoost("P", MoveSpeed)),
    // The damage by the health left crits for less than an attack does.
    Piece::Fix(Fix::CritWeight("Q", "TotalPercentHealthOnHit", Of("Q", "HealthCritMod"))),
    Piece::Mark {
        applied: &[Hit(Q), Hit(W)],
        spent: &[Attack],
        seconds: Some(Of("Q", "MarkDuration")),
        hits: &[Take("Q", "SecondAttackDamage"), Take("Q", "HealModVsChamps")],
    },
    Piece::Fix(Fix::ConditionalBoost("E", MoveSpeed)),
    // Farther the longer he holds it: halfway between a tap and all of it.
    Piece::Fix(Fix::Reaches("W", Of("W", "MinMissileRange+MaxBonusMissileRange*0.5"))),
    // He comes down on the one with the least health.
    Piece::Fix(Fix::LandsOn(&["R"], Target::Single)),
    Piece::Goes(Goes::Width("R", Num::Reach("ViegoRCast"))),
    // The others take the blow without what the missing health of the target adds.
    spreads(&[Hit(R)], Target::Area, &[Take("R", "TotalDamage")]),
];
