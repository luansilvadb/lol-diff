use gamedata::kit::BoostStat::AttackRange;
use gamedata::kit::HitKind::{Heal, True};
use gamedata::kit::Slot::E;
use gamedata::kit::StateKind::Untargetable;
use gamedata::kit::Trigger::Attack;
use gamedata::kit::When::AtBest;

use super::super::super::piece::{Fix, Gain, Num, Piece, Take};

use Num::{Casts, Of, Said};

const CUTS: Take = Take("P", "PercentHealth1000Cuts");

const fn cuts(at: &'static str, count: u8) -> Piece {
    Piece::Fix(Fix::AddPartOf { at, of: CUTS, share: None, count: Said(count), kind: None })
}

const fn healed(at: &'static str, count: u8) -> Piece {
    let share = Some("spell.GwenP:HealingPercent*0.01");
    Piece::Fix(Fix::AddPartOf { at, of: CUTS, share, count: Said(count), kind: Some(Heal) })
}

/// The most those cuts restore, one cap for each.
const fn most_healed(at: &'static str, count: u8) -> Piece {
    let of = Take("P", "healcap");
    Piece::Fix(Fix::AddPartOf { at, of, share: None, count: Said(count), kind: Some(Heal) })
}

pub const PIECES: &[Piece] = &[
    // The number left there is the cap of the heal, not what each hit restores.
    // <https://wiki.leagueoflegends.com/en-us/Template:Data_Gwen/A_Thousand_Cuts>
    Piece::Fix(Fix::When("P", "healcap", AtBest)),
    Piece::Fix(Fix::Explained("P", "Heal HealingPercent")),
    healed("P", 1),
    // It is a share of what got past the magic resistance.
    // <https://wiki.leagueoflegends.com/en-us/Gwen>
    Piece::Fix(Fix::HealsOffDealt("P")),
    Piece::Fix(Fix::HealsOffDealt("Q")),
    Piece::Fix(Fix::HealsOffDealt("R")),
    // Four attacks between two casts: one snip, one more for each stack, and the last.
    Piece::Fix(Fix::Count("Q", "MiniSwipeDamage", Said(5))),
    Piece::Fix(Fix::SplitKind {
        at: "Q",
        value: "MiniSwipeDamage",
        share: Of("Q", "TrueDamageConversion"),
        kind: True,
    }),
    Piece::Fix(Fix::SplitKind {
        at: "Q",
        value: "FinalSwipeDamage",
        share: Of("Q", "TrueDamageConversion"),
        kind: True,
    }),
    // The middle of each snip and each needle also cut.
    cuts("Q", 6),
    healed("Q", 6),
    most_healed("Q", 6),
    Piece::Fix(Fix::When("Q", "healcap", AtBest)),
    cuts("R", 9),
    healed("R", 9),
    most_healed("R", 9),
    Piece::Fix(Fix::When("R", "healcap", AtBest)),
    // All three casts, one, three and five needles.
    Piece::Fix(Fix::Explained("R", "mechanic")),
    // The first takes a quarter of a second, the other two half of one each.
    Piece::Fix(Fix::CastTime("R", Casts("GwenR", 2, "GwenRRecast"))),
    // Only for those outside the mist.
    Piece::Fix(Fix::DropState("W", Untargetable)),
    Piece::Fix(Fix::OnlyNear { at: "W", within: Of("W", "ZoneRadius"), seconds: Of("W", "ZoneDuration") }),
    Piece::During {
        slot: E,
        seconds: Some(Of("E", "BuffDuration")),
        on: &[Attack],
        hits: &[Take("E", "OnHitDamage")],
        controls: &[],
        gains: &[],
        states: &[],
        cooldown_less: None,
    },
    Piece::Fix(Fix::Boost(
        Gain { at: "E", stat: AttackRange, value: "BonusAttackRange", less: None },
        Some(Of("E", "BuffDuration")),
    )),
];
