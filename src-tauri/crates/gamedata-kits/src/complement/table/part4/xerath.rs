use gamedata::kit::Circumstance::{Far, Spot};
use gamedata::kit::ControlKind::Stun;
use gamedata::kit::Slot::P;
use gamedata::kit::Trigger::Attack;

use super::super::super::piece::{restore, Fix, Goes, Num, Piece, Restore};

use Num::{Of, Said};

pub const PIECES: &[Piece] = &[
    // An attack on a champion, once in so long; the wait is only on the wiki.
    Piece::Restores(Restore { every: Said(16), ..restore(P, &[Attack], "ChampionManaRestoreTT") }),
    // It gives mana, and its cooldown sets nothing else.
    Piece::Fix(Fix::Explained("P", "refund ")),
    Piece::Fix(Fix::Lasts("E", Stun, Of("E", "MinStunDuration"))),
    Piece::Fix(Fix::UpTo("E", Stun, Of("E", "MaxStunDuration"))),
    Piece::Fix(Fix::Times("R", "TooltipTotalDamage", "NumberOfShots")),
    // Each shot that lands makes the ones after it stronger.
    Piece::Fix(Fix::OncePerEarlier { at: "R", value: "RampDamageCalc", shots: "NumberOfShots" }),
    Piece::Fix(Fix::LandsAfter("W", Of("W", "DamageDelay"))),
    // Each shot falls from above, however far.
    Piece::Fix(Fix::Flight("R", "XerathLocusPulse")),
    // One shot after another, and nothing else meanwhile: five of them in the middle of a match.
    Piece::Fix(Fix::CastTime("R", Of("R", "CDPerShot*5"))),
    Piece::Fix(Fix::Over("R", "TooltipTotalDamage", Of("R", "CDPerShot*5"))),
    Piece::Fix(Fix::Over("R", "RampDamageCalc", Of("R", "CDPerShot*5"))),
    Piece::Goes(Goes::Width("W", Of("W", "275"))),
    Piece::Fix(Fix::HitNeeds("W", "SweetSpotTotalDamage", Spot)),
    Piece::Fix(Fix::ControlNeeds("E", Stun, Far)),
];
