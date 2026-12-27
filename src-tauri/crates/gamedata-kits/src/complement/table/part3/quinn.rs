use gamedata::kit::BoostStat::{AttackSpeed, MoveSpeed};
use gamedata::kit::ControlKind::{Disarm, KnockBack};
use gamedata::kit::Slot::{E, Q, R};
use gamedata::kit::Trigger::{Attack, Hit};

use super::super::super::piece::{Fix, Gain, Num, Piece, Take};

use Num::{Hundredths, Of, Said};

const QUICKER: &[Gain] = &[
    Gain { at: "W", stat: AttackSpeed, value: "AttackSpeedBonus*100", less: None },
    Gain { at: "W", stat: MoveSpeed, value: "MovespeedAmount*100", less: None },
];

pub const PIECES: &[Piece] = &[
    // Harrier: her abilities leave it, and Valor by himself every few seconds.
    Piece::Mark {
        applied: &[Hit(Q), Hit(E), Hit(R)],
        spent: &[Attack],
        seconds: Some(Of("P", "RevealDuration")),
        hits: &[Take("P", "BonusDamage")],
    },
    Piece::Rhythm {
        counted: &[Attack],
        per_attack: None,
        every: Said(1),
        wait: Some(("P", "spell.QuinnR:HarrierCooldown")),
        hits: &[Take("P", "BonusDamage")],
        controls: &[],
        gains: QUICKER,
        lasts: Some(Of("W", "BuffDuration")),
    },
    // The attack that follows an ability spends its mark, and that is what makes her quicker.
    Piece::Rhythm {
        counted: &[Hit(Q), Hit(E), Hit(R)],
        per_attack: None,
        every: Said(1),
        wait: None,
        hits: &[],
        controls: &[],
        gains: QUICKER,
        lasts: Some(Of("W", "BuffDuration")),
    },
    // Pressing the key only shows the area.
    Piece::Fix(Fix::DropBoosts("W")),
    // Champions are not disarmed.
    Piece::Fix(Fix::DropControl("Q", Disarm)),
    Piece::Fix(Fix::Lasts("E", KnockBack, Hundredths(50))),
    Piece::Fix(Fix::NoCast(&["E", "W"])),
    // She comes to a fight on Valor's back, and the strike as she lands is all of it that a fight sees:
    // nobody lets her stand for two seconds to call him again. The speed is gone with the first attack.
    Piece::Fix(Fix::NoCast(&["R"])),
    Piece::Fix(Fix::Cooldown("R", "120")),
    Piece::Fix(Fix::ConditionalBoost("R", MoveSpeed)),
    // How far she leaps back off the enemy, in no file (wiki).
    Piece::Fix(Fix::Dash { at: "E", distance: Some(Of("E", "525")), blink: false }),
];
