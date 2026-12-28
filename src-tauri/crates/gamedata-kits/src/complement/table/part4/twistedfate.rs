use gamedata::kit::ControlKind::Slow;
use gamedata::kit::Slot::W;
use gamedata::kit::StateKind::AttackReset;
use gamedata::kit::Trigger::{Attack, Hit};
use gamedata::kit::When::IfCondition;

use super::super::super::piece::{every_nth, restore, Fix, Num, Piece, Restore, Take};

use Num::{Hundredths, Said};

pub const PIECES: &[Piece] = &[
    every_nth(&[Attack], Said(4), &[Take("E", "BonusDamage")]),
    // One card per cast: the gold one, thrown as the attack itself.
    Piece::Fix(Fix::When("W", "BlueDamage", IfCondition)),
    Piece::Fix(Fix::When("W", "RedDamage", IfCondition)),
    Piece::Fix(Fix::ReplacesAttack("W", "GoldDamage")),
    Piece::Fix(Fix::Conditional("W", Slow)),
    // Three cards; the records of the key itself fly nowhere.
    Piece::Fix(Fix::AimedAs("Q", "SealFateMissile")),
    // The records time the animation: none of them makes the champion stop.
    Piece::Fix(Fix::NoCast(&["W"])),
    // Picking the card gives the attack back.
    Piece::Fix(Fix::State("W", AttackReset, None)),
    // A way to another lane, a second and a half standing still: no dash of a fight.
    Piece::Fix(Fix::DropDash("R")),
    // The blue card, one of the three. The fights throw the gold one, so this errs on the generous
    // side: who runs short of mana picks blue.
    Piece::Restores(Restore { share: Hundredths(33), ..restore(W, &[Hit(W)], "Effect6Amount") }),
];
