use gamedata::kit::BoostStat::{AttackSpeed, MoveSpeed};
use gamedata::kit::Circumstance::Far;
use gamedata::kit::ControlKind::{KnockUp, Root, Slow};
use gamedata::kit::HitKind::Magic;
use gamedata::kit::Slot::E;
use gamedata::kit::Target;
use gamedata::kit::Trigger::{AbilityHit, Attack};
use gamedata::kit::When::AtBest;

use super::super::super::piece::{passes_on, Fix, Gain, Num, Piece, Take};

use Num::{Of, Reach, Said};

pub const PIECES: &[Piece] = &[
    // The bonus is Nunu's too, once every ten seconds on the same target.
    Piece::Rhythm {
        counted: &[Attack, AbilityHit],
        per_attack: None,
        every: Said(1),
        wait: Some(("P", "10")),
        hits: &[],
        controls: &[],
        gains: &[
            Gain { at: "P", stat: AttackSpeed, value: "ASIncrease*100", less: None },
            Gain { at: "P", stat: MoveSpeed, value: "MSIncrease*100", less: None },
        ],
        lasts: Some(Of("P", "BloodBoilBaseDuration")),
    },
    // Three throws of three.
    Piece::Fix(Fix::Count("E", "TotalSnowballDamage", Said(9))),
    Piece::Fix(Fix::DropControl("E", Slow)),
    Piece::Fix(Fix::AddSlow { at: "E", percent: "SlowAmount*-100", seconds: Of("E", "SlowDuration") }),
    Piece::Fix(Fix::DropControl("E", Root)),
    Piece::Fix(Fix::AddControl("E", Root, Said(1))),
    Piece::Fix(Fix::LastsBy("E", Root, "RootDuration")),
    Piece::Fix(Fix::Instantly("R", "TotalShieldAmount")),
    // Few enemies stay for the whole channel.
    Piece::Fix(Fix::Add("R", Magic, "MaximumDamage", AtBest)),
    Piece::Fix(Fix::When("R", "MaximumDamage", AtBest)),
    // The records time the animation: none of them makes the champion stop.
    Piece::Fix(Fix::NoCast(&["E"])),
    // After the last volley, those hit by the snow who are still near.
    Piece::Later {
        slot: E,
        seconds: Of("E", "TotalSpellDuration"),
        within: Some(Reach("E")),
        hits: &[Take("E", "TotalRootDamage")],
        controls: &[("E", Root)],
    },
    // The snow slows and the shield is up from the start. The blast comes when it ends, "based on
    // channel time": stopped or let go early, it deals only as much as had gone by.
    Piece::Fix(Fix::ChannelsOn("R", Of("R", "ChannelDuration"))),
    Piece::Fix(Fix::BlowsAtEnd("R")),
    // The third of the damage is what whoever is rolled over takes. Champions meet the ball itself: he
    // rolls it for some three seconds, which grow it to a little over half, and does nothing else.
    Piece::Fix(Fix::Drop("W", "NoImpactSnowballDamage")),
    // The three-second roll is 60% of the game's five-second maximum damage time.
    Piece::Fix(Fix::UsuallyLess("W", "MaximumSnowballDamage", Num::Hundredths(60))),
    Piece::Fix(Fix::CastTime("W", Said(3))),
    Piece::Fix(Fix::Reaches("W", Of("W", "MaximumSnowballRollDistance"))),
    // Its own speed rises from 425 to 595 over levels 1–18; use their mean from the game data.
    Piece::Fix(Fix::Speed("W", Of("W", "MinimumSnowballMissileSpeed+AdditionalStartingSpeed+AdditionalSpeedPerLevel*8.5"))),
    // His attacks sweep past the target, which takes none of it.
    passes_on(&[Attack], Target::Cone, &[Take("P", "CleaveDamage")]),
    Piece::Fix(Fix::ControlNeeds("W", KnockUp, Far)),
];
