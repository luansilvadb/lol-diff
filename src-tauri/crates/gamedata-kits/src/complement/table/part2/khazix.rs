use gamedata::kit::ControlKind::Slow;
use gamedata::kit::Slot::{Q, R, W};
use gamedata::kit::Trigger::{Attack, Cast, Hit};
use gamedata::kit::When::Always;

use super::super::super::piece::{had_or_not, Fix, Num, Piece, Take};

use Num::{Of, Reach, Said};

const CLAWS: &str = "EvolvedReaperClaws";
const SPIKES: &str = "EvolvedSpikeRacks";

pub const PIECES: &[Piece] = &[
    // Each vanishing readies his next attack.
    Piece::Fix(Fix::When("P", "TotalDamage", Always)),
    Piece::Fix(Fix::AddSlow { at: "P", percent: "SlowAmount*100", seconds: Of("P", "SlowDuration") }),
    Piece::EveryNth {
        counted: &[Cast(R)],
        every: Said(1),
        hits: &[Take("P", "TotalDamage")],
        per_stack: &[],
        controls: &[("P", Slow)],
    },
    // One target with none of its own near is isolated.
    Piece::Fix(Fix::When("Q", "BaseDamage", Always)),
    Piece::Fix(Fix::OnlyMore { at: "Q", of: "IsoDamage", over: "BaseDamage" }),
    Piece::OnLone { on: &[Hit(Q)], within: Of("P", "IsolationRange"), more: &[Take("Q", "IsoDamage")] },
    // The longer leap is the evolved one's.
    Piece::Fix(Fix::Dash { at: "E", distance: Some(Reach("E")), blink: false }),
    Piece::Fix(Fix::NoCast(&["E"])),
    // Both are of evolved keys the ultimate's text speaks of.
    Piece::Fix(Fix::DropControl("R", Slow)),
    Piece::Fix(Fix::Explained("R", "refund")),
    Piece::Recast { slot: R, times: Said(1), seconds: Some(Of("R", "RecastWindow")), hits: &[] },
    // Two of the evolutions, one of which the ultimate gives with each rank.
    had_or_not(CLAWS),
    Piece::QuickerBy { slot: Q, name: CLAWS, every: Said(1), less: ("Q", "EvolutionIsolationCDRPercentage") },
    had_or_not(SPIKES),
    Piece::Fix(Fix::AddSlow { at: "W", percent: "SlowPercentage", seconds: Of("W", "SlowDuration") }),
    Piece::Milestone {
        name: SPIKES,
        at: Said(1),
        slot: Some(W),
        hits: &[],
        controls: &[("W", Slow)],
        boosts_of: None,
        gains: &[],
        charges: None,
        execute_below: None,
    },
    // Who fights one enemy up close stands in the blast.
    Piece::Fix(Fix::When("W", "HealAmount", Always)),
    // Nobody sees him come: the first attack of a fight has it too, once.
    Piece::OnCooldown { counted: &[Attack], cooldown: Said(60), hits: &[Take("P", "TotalDamage")] },
];
