use gamedata::kit::Circumstance::{self, Among, Far, Low};
use gamedata::kit::ControlKind::{Root, Slow, Stun};
use gamedata::kit::Slot::W;
use gamedata::kit::StateKind::Invisible;
use gamedata::kit::Trigger::{AbilityHit, Attack, Cast};

use super::super::super::piece::{Fix, Num, Piece, Take};

use Num::{Of, Said};

/// Water, rock or grass, as often one as another.
const ELEMENT: Circumstance = Among { have: 1, of: 3 };

pub const PIECES: &[Piece] = &[
    // A new element gives the slash back.
    Piece::Fix(Fix::Renewed("Q", Cast(W))),
    // One element at a time: ice holds, rock hurts, grass hides.
    Piece::Fix(Fix::Conditional("Q", Root)),
    Piece::Fix(Fix::Conditional("Q", Slow)),
    Piece::Fix(Fix::Explained("Q", "boost MoveSpeed")),
    Piece::Fix(Fix::Dash { at: "W", distance: Some(Of("W", "TravelDistance")), blink: false }),
    Piece::Fix(Fix::NoCast(&["E"])),
    // One stun, shorter the further the shockwave has gone.
    Piece::Fix(Fix::DropControl("R", Stun)),
    Piece::Fix(Fix::AddControl("R", Stun, Of("R", "StunDurationMin"))),
    Piece::Fix(Fix::UpTo("R", Stun, Of("R", "StunDuration"))),
    // The tooltip writes the wait in words; what the records call by its name is an older one.
    Piece::OnCooldown { counted: &[Attack, AbilityHit], cooldown: Said(25), hits: &[Take("P", "FinalDamage")] },
    // A new element also gives the passive back, on everyone.
    Piece::Primed {
        counted: &[Cast(W)],
        needs: Said(1),
        seconds: None,
        on: &[Attack, AbilityHit],
        hits: &[Take("P", "FinalDamage")],
        controls: &[],
    },
    // One of the three elements, and the rock only below that line of health.
    Piece::Fix(Fix::ControlNeeds("Q", Root, ELEMENT)),
    Piece::Fix(Fix::ControlNeeds("Q", Slow, ELEMENT)),
    Piece::Fix(Fix::StateNeeds("Q", Invisible, ELEMENT)),
    Piece::Fix(Fix::HitNeeds("Q", "TremorDamage", ELEMENT)),
    Piece::Fix(Fix::HitNeeds("Q", "TremorDamage", Low)),
    Piece::Fix(Fix::ControlNeeds("R", Stun, Far)),
];
