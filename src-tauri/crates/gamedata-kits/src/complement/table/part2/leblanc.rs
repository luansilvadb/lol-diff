use gamedata::kit::ControlKind::Root;
use gamedata::kit::Slot::{E, Q, R, W};
use gamedata::kit::StateKind::Invisible;
use gamedata::kit::Trigger::{Hit, Takedown};
use gamedata::kit::When::Always;

use super::super::super::piece::{restore, Fix, Num, Piece, Restore, Take};

use Num::{Hundredths, Of, Said};

pub const PIECES: &[Piece] = &[
    // Invisible for a second, once her health is low: the tooltip writes the 40% in words.
    Piece::Fix(Fix::DropState("P", Invisible)),
    Piece::Lifeline { below: Hundredths(40), cooldown: ("P", "Cooldown"), hits: &[] },
    Piece::Mark {
        applied: &[Hit(Q)],
        spent: &[Hit(Q), Hit(W), Hit(E), Hit(R)],
        seconds: Some(Of("Q", "MarkDuration")),
        hits: &[Take("Q", "MarkDamage")],
    },
    // A chain that holds ends in the root.
    Piece::Fix(Fix::When("E", "DelayedDamage", Always)),
    Piece::Fix(Fix::Certain("E", Root)),
    // The mimic deals one of these, after which ability she cast last.
    Piece::Fix(Fix::Give(Take("R", "RQ1Damage"), "LeblancRQ")),
    Piece::Fix(Fix::Give(Take("R", "RQ2Damage"), "LeblancRQ")),
    Piece::Fix(Fix::Give(Take("R", "RWDamage"), "LeblancRW")),
    Piece::Fix(Fix::Give(Take("R", "RE1Damage"), "LeblancRE")),
    Piece::Fix(Fix::Give(Take("R", "RE2Damage"), "LeblancRE")),
    Piece::Fix(Fix::DropControl("R", Root)),
    Piece::Fix(Fix::Lasts("LeblancRE", Root, Of("E", "RootDuration"))),
    Piece::Fix(Fix::NoCast(&["W", "LeblancRW"])),
    // Only who stays chained to her to the end.
    Piece::Later {
        slot: E,
        seconds: Of("E", "TetherDuration"),
        within: Some(Of("E", "TetherDistance")),
        hits: &[Take("E", "DelayedDamage")],
        controls: &[("E", Root)],
    },
    Piece::Fix(Fix::Dash { at: "LeblancRW", distance: Some(Num::Reach("LeblancRW")), blink: false }),
    // A takedown with it gives the cost back.
    // Only whom it kills brings it back.
    Piece::Fix(Fix::OwnBlow("Q")),
    Piece::Fix(Fix::OwnBlow("LeblancRQ")),
    Piece::Restores(Restore { amount: None, of_cost: Some((Q, Said(1))), ..restore(Q, &[Takedown], "") }),
];
