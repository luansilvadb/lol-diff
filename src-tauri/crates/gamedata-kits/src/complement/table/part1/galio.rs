use gamedata::kit::BoostStat::{MagicReduction, PhysicalReduction};
use gamedata::kit::Trigger::{Attack, Attacked};
use gamedata::kit::When::Always;
use gamedata::kit::{LeapTo, Target, Whom};

use super::super::super::piece::{spreads_every, Fix, Gain, Goes, Num, Piece, Take};

use Num::{Channel, Of, Said};

// Half of the charge, and what lingers after it.
const GUARDED: Num = Of("W", "MaxChargeDuration*0.5+DRLingerDuration");

pub const PIECES: &[Piece] = &[
    Piece::Fix(Fix::ReplacesAttack("P", "TotalDamage")),
    Piece::OnCooldown {
        counted: &[Attack],
        cooldown: Of("P", "PassiveCooldownModified"),
        hits: &[Take("P", "TotalDamage")],
    },
    // Aimed at someone, the two gusts always meet.
    Piece::Fix(Fix::When("Q", "PercentSuperQDamageTT", Always)),
    // There from the start of a fight, whatever the key does.
    Piece::OnCooldown {
        counted: &[Attacked],
        cooldown: Of("W", "PassiveShieldOOCTimer"),
        hits: &[Take("W", "TotalPassiveShield")],
    },
    Piece::Fix(Fix::Boost(
        Gain { at: "W", stat: MagicReduction, value: "MagicDamageReduction", less: None },
        Some(GUARDED),
    )),
    Piece::Fix(Fix::Boost(
        Gain { at: "W", stat: PhysicalReduction, value: "PhysicalDamageReduction", less: None },
        Some(GUARDED),
    )),
    // The shield it gives the allies where he lands is that of the W's passive.
    Piece::Fix(Fix::Explained("R", "shield")),
    Piece::Fix(Fix::AddPartOf {
        at: "R",
        of: Take("W", "TotalPassiveShield"),
        share: None,
        count: Said(1),
        kind: None,
    }),
    Piece::Goes(Goes::To("R", "TotalPassiveShield", Whom::OtherAllies)),
    Piece::Fix(Fix::CastTime("R", Channel("R"))),
    // Not at an enemy, but he lands seconds later, for all to see.
    Piece::Goes(Goes::Aimed("R", true)),
    // He lands where a friend stands.
    Piece::Fix(Fix::Dash { at: "R", distance: Some(Num::Reach("R")), blink: true }),
    Piece::Goes(Goes::Leap("R", LeapTo::Ally)),
    // The blow is for everyone around.
    spreads_every(&[Attack], ("P", "PassiveCooldownModified"), Target::Area, &[Take("P", "TotalDamage")]),
];
