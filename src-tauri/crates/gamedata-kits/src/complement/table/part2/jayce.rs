use gamedata::kit::BoostStat::{Armor, AttackSpeed, MagicResist, MoveSpeed};
use gamedata::kit::ControlKind::Slow;
use gamedata::kit::HitKind::Magic;
use gamedata::kit::Slot::{E, Q, R, W};
use gamedata::kit::Target;
use gamedata::kit::Trigger::{Attack, Hit};
use gamedata::kit::When::{Always, IfCondition};

use gamedata::kit::Whom;

use super::super::super::piece::{Fix, Gain, Goes, Num, Piece, Take};

use Num::{Hundredths, Of, Said};

use super::super::super::piece::{restore, Restore};

pub const PIECES: &[Piece] = &[
    Piece::Fix(Fix::Form(Q, "JayceShockBlast")),
    Piece::Fix(Fix::Form(W, "JayceHyperCharge")),
    Piece::Fix(Fix::Form(E, "JayceAccelerationGate")),
    // The orb goes through the gate, which takes twice as long as it to come back: half of the time it
    // has the 40% more.
    Piece::Fix(Fix::Scale("JayceShockBlast", "EmpoweredDamage", Hundredths(86))),
    Piece::Fix(Fix::When("JayceShockBlast", "EmpoweredDamage", Always)),
    Piece::Fix(Fix::When("JayceShockBlast", "Damage", IfCondition)),
    // The speed goes with the three attacks: about a second at the fastest there is.
    Piece::Fix(Fix::Empowers(
        "JayceHyperCharge",
        Of("JayceHyperCharge", "NumAttacks"),
        Some(Of("JayceHyperCharge", "Duration")),
    )),
    Piece::Fix(Fix::Boost(
        Gain { at: "JayceHyperCharge", stat: AttackSpeed, value: "PercentIncreasedAS*100", less: None },
        Some(Said(1)),
    )),
    // The gate speeds whoever goes through it.
    Piece::Goes(Goes::Boost("JayceAccelerationGate", MoveSpeed, Whom::Team)),
    Piece::Fix(Fix::NoCast(&["Q", "W", "R", "JayceHyperCharge", "JayceAccelerationGate"])),
    // The base keys are the hammer's; the ultimate swaps to the cannon.
    Piece::Transform {
        slot: Some(R),
        forms: &["JayceShockBlast", "JayceHyperCharge", "JayceAccelerationGate"],
        seconds: None,
        boosts_of: None,
        gains: &[],
        attack_range: Some(Of("R", "RangedFormRangeIncrease")),
    },
    // Back to the hammer, the next attack hurts more and he stands harder.
    Piece::Fix(Fix::Add("R", Magic, "Damage", Always)),
    Piece::Fix(Fix::NextAttack("R", "Damage")),
    // Every other use of the key.
    Piece::Fix(Fix::Scale("R", "Damage", Hundredths(50))),
    Piece::InForm {
        form: None,
        hits: &[],
        controls: &[],
        gains: &[
            Gain { at: "R", stat: Armor, value: "Resists", less: None },
            Gain { at: "R", stat: MagicResist, value: "Resists", less: None },
        ],
    },
    // The hammer comes down on everyone around the target.
    Piece::Spreads {
        on: &[Hit(Q)],
        every: Said(1),
        cooldown: None,
        over: Target::Area,
        from: None,
        also: &[Take("Q", "Damage")],
        only: &[],
        controls: &[("Q", Slow)],
    },
    // Each attack with the hammer, which is half of his attacks.
    Piece::Restores(Restore { share: Hundredths(50), ..restore(W, &[Attack], "ManaGain") }),
];
