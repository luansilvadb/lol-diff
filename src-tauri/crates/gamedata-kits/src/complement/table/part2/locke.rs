use gamedata::kit::BoostStat::AttackSpeed;
use gamedata::kit::ControlKind::Slow;
use gamedata::kit::Slot::{E, Q, R, W};
use gamedata::kit::Trigger::{Attack, Hit, Takedown};

use super::super::super::piece::{Fix, Num, Piece, Take};

use Num::{Hundredths, Of, Said};

pub const PIECES: &[Piece] = &[
    Piece::Fix(Fix::GrowsTo {
        at: "P",
        low: "MinOnHitDamage",
        high: "MaxOnHitDamage",
        target: true,
        full: Hundredths(70),
    }),
    // One cast throws three nails; what they leave goes off at once with the next attack.
    Piece::Fix(Fix::Count("Q", "MissileDamage", Of("Q", "Ammo"))),
    Piece::Fix(Fix::Instantly("Q", "NailDamage")),
    Piece::Fix(Fix::Count("Q", "NailDamage", Of("Q", "MaxStacks"))),
    Piece::Fix(Fix::Scale("Q", "NailDamage", Of("Q", "1+ThreeMarkBonusPercent*0.01"))),
    Piece::Mark {
        applied: &[Hit(Q)],
        spent: &[Attack, Hit(E)],
        seconds: Some(Of("Q", "NailDuration")),
        hits: &[Take("Q", "NailDamage")],
    },
    // The key's own record gives no cast time, that of what it throws does.
    Piece::Fix(Fix::CastTime("Q", Num::Cast("LockeQMissile"))),
    // The slow of the last nail.
    Piece::Fix(Fix::Lasts("Q", Slow, Of("Q", "SlowDuration3"))),
    Piece::Fix(Fix::Strength("Q", Slow, "SlowAmount3*100")),
    Piece::Fix(Fix::Explained("Q", "control Slow")),
    Piece::Fix(Fix::Explained("Q", "mechanic")),
    // Only the speed he runs with decays.
    Piece::Fix(Fix::BoostLasts("W", AttackSpeed, Of("W", "BaseDuration"))),
    // What he stores of the damage taken comes back when the soul goes out. The health it costs is
    // damage of his own, under the cap as the game's text reads; the wiki adds it on top of the cap.
    // <https://wiki.leagueoflegends.com/en-us/Locke>
    Piece::Fix(Fix::Drop("W", "DamageRestoreAmount")),
    Piece::GivesBack {
        slot: W,
        seconds: Of("W", "BaseDuration"),
        first: ("W", "1"),
        first_seconds: Said(0),
        share: ("W", "1"),
        most: Some(("W", "DamageRestoreAmount")),
        missed: None,
    },
    // The most health the extra healing can leave him with, not a heal.
    Piece::Fix(Fix::Drop("W", "MaxHealingThreshold")),
    Piece::Fix(Fix::ForEachMissing { at: "W", value: "AdditionalHeal", each: "1" }),
    // The second dash is a strike of its own, which applies on-hit effects.
    Piece::Fix(Fix::Instantly("E", "DashDamage")),
    Piece::Fix(Fix::OnHit("E", "DashDamage")),
    Piece::Fix(Fix::Renewed("E", Takedown)),
    // Each champion sealed for good raises the line the next ones are sealed at.
    Piece::Execute { slot: R, below: ("R", "{6c540a3a}") },
    Piece::Counter {
        name: "Sealed",
        stacks: Some("{b5c3348f}"),
        per: &[Takedown],
        max: None,
        boosts_of: None,
        gains: &[],
    },
    Piece::Fix(Fix::RefundOfWhole { at: "R", on: Takedown, share: "CooldownReduction" }),
    Piece::Fix(Fix::Flight("R", "LockeR")),
];
