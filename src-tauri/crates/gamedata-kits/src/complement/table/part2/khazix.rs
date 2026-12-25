use gamedata::kit::ControlKind::Slow;
use gamedata::kit::Slot::{Q, R, W};
use gamedata::kit::Trigger::{Attack, Cast};
use gamedata::kit::When::{Always, IfCondition};

use super::super::super::piece::{Fix, Num, Piece, Take};

use Num::{Of, Reach, Said};

const CLAWS: &str = "EvolvedReaperClaws";
const SPIKES: &str = "EvolvedSpikeRacks";

// One of the evolutions the ultimate gives with each rank: had or not.
const fn evolution(name: &'static str) -> Piece {
    Piece::Counter { name, stacks: None, per: &[], max: Some(Said(1)), boosts_of: None, gains: &[] }
}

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
    Piece::Fix(Fix::When("Q", "IsoDamage", Always)),
    Piece::Fix(Fix::When("Q", "BaseDamage", IfCondition)),
    // The longer leap is the evolved one's.
    Piece::Fix(Fix::Dash { at: "E", distance: Some(Reach("E")), blink: false }),
    Piece::Fix(Fix::NoCast(&["E"])),
    // Both are of evolved keys the ultimate's text speaks of.
    Piece::Fix(Fix::DropControl("R", Slow)),
    Piece::Fix(Fix::Explained("R", "refund")),
    Piece::Recast { slot: R, times: Said(1), seconds: Some(Of("R", "RecastWindow")), hits: &[] },
    evolution(CLAWS),
    Piece::QuickerBy { slot: Q, name: CLAWS, every: Said(1), less: ("Q", "EvolutionIsolationCDRPercentage") },
    evolution(SPIKES),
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
