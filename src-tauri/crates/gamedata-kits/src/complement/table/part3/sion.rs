use gamedata::kit::Circumstance::Far;
use gamedata::kit::ControlKind::{KnockBack, KnockUp, Slow, Stun};
use gamedata::kit::Slot::W;
use gamedata::kit::StateKind::CcImmune;
use gamedata::kit::When::Always;
use gamedata::kit::{BoostStat, Target};

use super::super::super::piece::{Fix, Gain, Goes, Num, Piece, Take};

use Num::{Hundredths, Of, Said};

pub const PIECES: &[Piece] = &[
    // Only once dead. His health then runs out by itself in seven seconds, or in about five with
    // somebody hitting him, and all he can do is attack.
    Piece::Fix(Fix::When("P", "PercentMaxHP", Always)),
    // "Attacks extremely fast" is all the tooltip says and no record holds the figure: the wiki's data
    // of the passive fixes it at 1.75, whatever raises or slows attack speed.
    // <https://wiki.leagueoflegends.com/en-us/Template:Data_Sion/Glory_in_Death>
    Piece::PastDeath {
        seconds: Said(5),
        casts: false,
        attacks: true,
        hits: &[Take("P", "PercentMaxHP")],
        attack_speed: Some(Hundredths(175)),
    },
    // Thrown up and held at once: the hold is the longer one. The slow is a moment's.
    Piece::Fix(Fix::DropControl("Q", KnockUp)),
    Piece::Fix(Fix::Lasts("Q", Slow, Hundredths(25))),
    Piece::Fix(Fix::When("W", "TotalDamage", Always)),
    Piece::Fix(Fix::DropBoost("W", BoostStat::Health)),
    // Only minions and monsters fly.
    Piece::Fix(Fix::DropControl("E", KnockBack)),
    // Three seconds of charge are worth all of the damage; it goes on for up to eight.
    Piece::Fix(Fix::StateFor("R", CcImmune, Said(3))),
    // Stacks come from farming: a takedown is worth more than the one stack it would add.
    Piece::Counter {
        name: "SoulFurnaceKills",
        stacks: None,
        per: &[],
        max: None,
        boosts_of: None,
        gains: &[Gain { at: "W", stat: BoostStat::Health, value: "HPPerKill", less: None }],
    },
    // The records time the animation: none of them makes the champion stop.
    Piece::Fix(Fix::NoCast(&["W"])),
    // It goes no farther than the first it meets.
    Piece::Fix(Fix::LandsOn(&["E"], Target::Single)),
    // The axe falls just before him, and farther the longer he holds it.
    Piece::Fix(Fix::Reaches("Q", Of("Q", "720"))),
    Piece::Goes(Goes::Width("Q", Num::Width("SionQMissile"))),
    // The shield can be blown up three seconds later, on whoever is near by then.
    Piece::Later {
        slot: W,
        seconds: Of("W", "DetonateRecastCooldown"),
        within: Some(Num::Reach("W")),
        hits: &[Take("W", "TotalDamage")],
        controls: &[],
    },
    Piece::Fix(Fix::Dash { at: "R", distance: Some(Num::Reach("R")), blink: false }),
    Piece::Fix(Fix::HitNeeds("R", "MaxDamageTotal", Far)),
    Piece::Fix(Fix::ControlNeeds("R", Stun, Far)),
];
