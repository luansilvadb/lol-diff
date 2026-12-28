use gamedata::kit::Circumstance::Another;
use gamedata::kit::ControlKind::{Pull, Slow, Stun};
use gamedata::kit::HitKind::{Physical, True};
use gamedata::kit::Slot::{P, R, W};
use gamedata::kit::Trigger::Hit;
use gamedata::kit::{Stat, Target};

use super::super::super::piece::{Fix, Goes, Num, Piece, Take};

use Num::{Hundredths, Of, Said};

pub const PIECES: &[Piece] = &[
    // Jab, then a hook thrown eight times as fast: the two take the time of 1.125 attacks. So to
    // every attack at his own pace he adds 78% of another, and 89% of a hook's bonus.
    Piece::Fix(Fix::AddShareOfAttack("P", Physical, "JabDamagePercent*78")),
    Piece::Fix(Fix::OnHit("P", "JabDamagePercent")),
    // The hook applies on-hit effects whole, as many more times as it adds attacks.
    Piece::OnHitShare { slot: P, take: Take("P", "JabDamagePercent"), share: Hundredths(78), times: None },
    Piece::Fix(Fix::Scale("P", "RightPunchBonus", Hundredths(89))),
    Piece::Fix(Fix::PerAttack("P", "RightPunchBonus")),
    Piece::Fix(Fix::Explained("P", "trigger")),
    Piece::Fix(Fix::ForEachMissing { at: "P", value: "TooltipRegenPerMissingHealthCalc", each: "MissingHealthUnit*5" }),
    Piece::Fix(Fix::Every("P", "TooltipRegenPerMissingHealthCalc", Said(1), None)),
    Piece::Fix(Fix::Empowers("Q", Said(2), Some(Of("Q", "Duration")))),
    Piece::Fix(Fix::NoCast(&["Q"])),
    // Grit: the damage taken, up to half of his health, comes back as a shield and as damage.
    Piece::KeepsDamage {
        slot: W,
        share: ("W", "DamageStored*100"),
        max: Some(("W", "MaxGrit")),
        seconds: Of("W", "ShieldMaxDuration"),
        healed: None,
    },
    // Grit is gone four seconds after the blow that gave it: about half of all he has lost by then.
    Piece::Fix(Fix::AddShareOf {
        at: "W",
        kind: True,
        value: "DamageConversion*0.5",
        of: Stat::MissingHealth,
        target: false,
    }),
    // Both sides of him are pulled in.
    Piece::Fix(Fix::AddControl("E", Pull, Said(0))),
    // How far it goes is in no file.
    Piece::Fix(Fix::Reaches("W", Of("W", "790"))),
    Piece::Goes(Goes::Width("W", Of("W", "300"))),
    Piece::Fix(Fix::Explained("W", "Shield ShieldConversion")),
    Piece::Fix(Fix::Explained("W", "True f1")),
    Piece::Fix(Fix::Explained("W", "shield")),
    // As far as the one he grabs (the record's DistanceToFirstHit); what he goes past that, the
    // enemy goes too.
    Piece::Fix(Fix::Dash { at: "R", distance: Some(Num::Of("R", "DistanceToFirstHit")), blink: false }),
    Piece::Fix(Fix::NoCast(&["R"])),
    // He carries the target, and strikes when both land.
    Piece::Fix(Fix::CastTime("R", Of("R", "GrabDuration"))),
    Piece::Fix(Fix::Over("R", "DamageCalc", Of("R", "GrabDuration"))),
    // They land on whoever is there.
    Piece::Spreads {
        on: &[Hit(R)],
        every: Said(1),
        cooldown: None,
        over: Target::Area,
        from: None,
        also: &[Take("R", "DamageCalc")],
        only: &[],
        controls: &[("R", Slow)],
    },
    Piece::Fix(Fix::ControlNeeds("E", Stun, Another)),
];
