//! Stacks a champion or a rune brings from earlier in the match, when nobody says how many.
//!
//! This is the only file that knows names. The rates are of an ordinary player: each is written
//! next to what it comes to at 15 and 30 minutes, which is what they were chosen by. A figure
//! informed in `Person::counters` always wins.

use gamedata::gear::{Growth, GrowthEvent};

/// Stacks a minute, and the minute they start coming.
struct Rate {
    name: &'static str,
    per_minute: f64,
    from: f64,
}

const fn rate(name: &'static str, per_minute: f64, from: f64) -> Rate {
    Rate { name, per_minute, from }
}

const CHAMPIONS: [Rate; 24] = [
    // Aurelion Sol: 95 and 215.
    rate("Stardust", 8.0, 3.0),
    // Bard: 25 and 52.
    rate("Chimes", 1.8, 1.0),
    // Bel'Veth, two from each large monster or champion: 39 and 84.
    rate("Lavender", 3.0, 2.0),
    // Cho'Gath, six at most from minions and one from each champion: 3 and 8.
    rate("FeastStacks", 0.33, 6.0),
    // Kha'Zix, had or not, one with each rank of the ultimate: claws at 8 minutes, spikes at 14.
    rate("EvolvedReaperClaws", 1.0, 7.0),
    rate("EvolvedSpikeRacks", 1.0, 13.0),
    // Gangplank, 500 silver serpents for each, had or not: at 11 and 16 minutes.
    rate("Fire at Will", 1.0, 10.0),
    rate("Death's Daughter", 1.0, 15.0),
    // Garen, one from each unit killed: 98 and 203, of 150 that count.
    rate("CourageKills", 7.0, 1.0),
    // Kindred: 4 and 8.
    rate("KindredMarks", 0.3, 3.0),
    // Locke, one from each champion his ultimate seals: 1 and 4.
    rate("Sealed", 0.2, 8.0),
    // Nasus: 200 and 425.
    rate("SiphoningStrikeStacks", 15.0, 1.5),
    // Senna: 34 and 70.
    rate("SennaSouls", 2.4, 1.0),
    // Shyvana, three from each champion or epic monster and one from what is large: 50 and 105.
    rate("Scalemail", 3.7, 1.5),
    // Smolder: 115 and 240; the 225 that change his Q come at 28 minutes.
    rate("DragonPractice", 8.3, 1.0),
    // Thresh: 27 and 57.
    rate("Souls", 2.0, 1.5),
    // Sion, one from each unit killed: 91 and 189.
    rate("SoulFurnaceKills", 6.5, 1.0),
    // Sona: 58 and 126, of 120 that count.
    rate("Accelerando", 4.5, 2.0),
    // Swain: 12 and 27.
    rate("SoulFragment", 1.0, 3.0),
    // Syndra, half of them from ranking abilities up: 70 and 145, of 120 that count.
    rate("SplintersOfWrath", 5.0, 1.0),
    // Veigar: 130 and 280.
    rate("PhenomenalEvil", 10.0, 2.0),
    // Viktor, twenty from each takedown, ten from a siege minion and one from the others: 229 and
    // 484; his keys change at 100, 200 and 300, which is 8, 14 and 20 minutes.
    rate("HexFragments", 17.0, 1.5),
    // Runes and items whose formulas name their count.
    rate("Dark Harvest", 0.35, 3.0),
    rate("Eminence", 0.2, 10.0),
];

pub(crate) fn estimate(name: &str, minute: f64) -> Option<f64> {
    let known = CHAMPIONS.iter().find(|rate| rate.name == name)?;
    Some((known.per_minute * (minute - known.from)).max(0.0).floor())
}

/// How often what fills a rune happens to an ordinary player, in a minute.
fn events_per_minute(event: GrowthEvent) -> f64 {
    use GrowthEvent::*;
    match event {
        Attack => 30.0,
        AbilityHit | ChampionHit => 1.0,
        Takedown => 0.4,
        Kill => 0.17,
        Assist => 0.25,
        MinionKill => 6.0,
        MinionDeathNearby => 8.0,
        MonsterKill => 0.5,
        LargeMonsterKill => 0.1,
        EpicMonsterKill => 0.1,
        Second => 60.0,
        Minute => 1.0,
        Gold => 0.0,
    }
}

/// Runes come from the first minute, unlike items, whose units the caller knows.
pub(crate) fn rune_units(growth: &Growth, minute: f64) -> f64 {
    if let Some(known) = estimate(&growth.name, minute) {
        return known;
    }
    let by_events: f64 =
        growth.sources.iter().map(|source| source.units * events_per_minute(source.event)).sum::<f64>();
    by_events * minute.max(0.0)
}
