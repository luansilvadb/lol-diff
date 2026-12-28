use gamedata::kit::BoostStat::AttackSpeed;
use gamedata::kit::ControlKind::Stun;
use gamedata::kit::LeapTo;
use gamedata::kit::Slot::{Q, R};
use gamedata::kit::StateKind::AttackReset;
use gamedata::kit::When::Always;

use super::super::super::piece::{Fix, Gain, Goes, Num, Piece, Take};

use Num::{Hundredths, Of, Reach, Rest, Said};

pub const PIECES: &[Piece] = &[
    // Each cast arms one attack: it comes faster and is magic as a whole.
    Piece::Fix(Fix::DropBoosts("P")),
    Piece::Fix(Fix::Boost(
        Gain { at: "P", stat: AttackSpeed, value: "PassiveAttackSpeed*100", less: None },
        Some(Of("P", "PassiveDuration")),
    )),
    Piece::Fix(Fix::Empowers("P", Said(1), Some(Of("P", "PassiveDuration")))),
    Piece::Fix(Fix::ReplacesAttack("P", "PassiveDamage")),
    Piece::Fix(Fix::Crit("P", "PassiveDamage")),
    // What the enemies around the target take.
    Piece::Fix(Fix::Drop("P", "PassiveAoEDamage")),
    Piece::AfterCast { seconds: Some(Of("P", "PassiveDuration")), hits: &[Take("P", "PassiveDamage")] },
    // It heals on every champion hit, twice as much when he is low.
    Piece::Fix(Fix::When("W", "MinHealing", Always)),
    Piece::Fix(Fix::GrowsTo {
        at: "W",
        low: "MinHealing",
        high: "MaxHealing",
        target: false,
        full: Rest("W", "MaxExecuteThreshold"),
    }),
    Piece::Fix(Fix::DropState("W", AttackReset)),
    Piece::Fix(Fix::DropState("R", AttackReset)),
    Piece::Fix(Fix::AddControl("E", Stun, Of("E", "KnockUpDuration"))),
    // The chain takes him to whoever it catches: he gets as far as it does.
    Piece::Fix(Fix::Dash { at: "E", distance: Some(Reach("E")), blink: false }),
    // The records time the animation: none of them makes the champion stop.
    Piece::Fix(Fix::NoCast(&["E"])),
    // The chains go off where they crossed, a while after they landed.
    Piece::Later {
        slot: Q,
        seconds: Of("Q", "DetonationDelay"),
        within: Some(Of("Q", "Q2AoE")),
        hits: &[Take("Q", "ExplosionDamage")],
        controls: &[],
    },
    Piece::Fix(Fix::Dash { at: "W", distance: Some(Of("W", "400")), blink: false }),
    Piece::Goes(Goes::Leap("W", LeapTo::Enemy)),
    // What he takes turns attack damage into ability power at these rates, which only the wiki
    // gives.
    Piece::Hijack { slot: R, per_attack_damage: Hundredths(60), per_bonus_attack_damage: Hundredths(40) },
];
