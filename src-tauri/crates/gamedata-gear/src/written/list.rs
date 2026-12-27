//! Every number the game's records do not hold, with where it comes from. A recipe that needs one
//! takes it from here, and nowhere else.

use super::Written;

const WIKI: &str = "wiki.leagueoflegends.com";
const TEXT: &str = "the game's tooltip, which writes it out";
const TEAM: &str = "a team has five champions";
const ESTIMATE: &str = "estimated from the wiki's flight and stay: the game gives no figure";

const fn quoted(effect: &'static str, value: f64, words: &'static str) -> Written {
    Written { effect, value, words, quoted: true, source: TEXT }
}

const fn unquoted(effect: &'static str, value: f64, words: &'static str, source: &'static str) -> Written {
    Written { effect, value, words, quoted: false, source }
}

/// Seconds the empowered attack is kept after a cast.
pub const SPELLBLADE_WINDOW: Written = unquoted("Spellblade", 10.0, "within {} seconds", WIKI);
/// Seconds between calling the beam and its landing.
pub const INTERVENTION_DELAY: Written = quoted("Intervention", 2.5, "after {} seconds");
pub const EXPLOSION_DELAY: Written = unquoted("Void Explosion", 0.5, "after a {}-second delay", WIKI);
pub const TRIUMPH_DELAY: Written = unquoted("Triumph", 1.0, "after a {}-second delay", WIKI);
/// Units around where the comet lands.
pub const COMET_RADIUS: Written = unquoted("Arcane Comet", 140.0, "within {} units", WIKI);
pub const ROCKETBELT_DASH: Written = unquoted("Supersonic", 275.0, "dash {} units", WIKI);
/// Seconds before Aery can be sent again: its flight, its stay on the target and its way back.
pub const AERY_AWAY: Written = unquoted("Summon Aery", 3.0, "returns after {} seconds", ESTIMATE);
/// How far the strike spreads from a target that dies before it.
pub const SQUALL_RADIUS: Written = unquoted("Squall", 600.0, "within {} units", WIKI);
/// The share of health that has to be missing for the most regeneration.
pub const ENDURING_FULL_AT: Written = unquoted("Enduring Focus", 0.75, "{}% missing", WIKI);
/// Seconds the healing past full health stays as maximum health.
pub const LIGHTSHIELD_EXCESS: Written = unquoted("Lightshield Strike", 8.0, "bonus health for {} seconds", WIKI);
pub const SEETHING_EVERY: Written = quoted("Seething Strike", 3.0, "every {} Attack");
/// Light and dark attacks take turns.
pub const JUXTAPOSITION_EVERY: Written = quoted("Juxtaposition", 2.0, "Alternate between");
pub const CLAWING_HITS: Written = quoted("Clawing Shadows", 3.0, "champion {} times");
pub const SKIPPER_EVERY: Written = quoted("Skipper", 5.0, "Every {} Attack");
/// Seconds an attack takes off the cooldown.
pub const BULLSEYE_REFUND: Written = quoted("Bullseye", 1.0, "by {} second");
/// What a champion is worth in charges against anything else.
pub const MANAFLOW_CHAMPION: Written = quoted("Manaflow", 2.0, "doubled vs");
pub const ECLIPSE_HITS: Written = quoted("Ever Rising Moon", 2.0, "with {} separate");
pub const ELECTROCUTE_HITS: Written = quoted("Electrocute", 3.0, "with {} separate");
pub const CONQUEROR_STACKS: Written = quoted("Conqueror", 2.0, "grant {} stacks");
pub const CONQUEROR_RANGED_ATTACK: Written = quoted("Conqueror", 1.0, "only {} stack");
/// The stacks of Jack of All Trades at which each bonus comes.
pub const JACK_FIRST: Written = quoted("Jack Of All Trades", 5.0, "at {} and 10 stacks");
pub const JACK_SECOND: Written = quoted("Jack Of All Trades", 10.0, "at 5 and {} stacks");
/// What the elixir's figure for mana regeneration is multiplied by to give percent.
pub const SORCERY_REGEN: Written = quoted("Elixir of Sorcery", 5.0, "Effect6Amount*{}@");
pub const HALF_HEALTH: Written = quoted("Now and Forever", 0.5, "above {} Health");
pub const FROSTFIRE_TICK: Written = quoted("Frostfire Tempest", 1.0, "per second");
pub const HATEFOG_TICK: Written = quoted("Hatefog", 1.0, "per second");
pub const CONSONANCE_TICK: Written = quoted("Consonance", 1.0, "each second");
/// Seconds a shield stays weak after the owner's hit: until about the next one.
pub const CRACKED_FOR: Written =
    unquoted("Crack the Shell", 1.5, "for {} seconds", "chosen here: about the time between two hits");
/// Where a bonus that grows all fight long has no cap, the sheets stop here.
pub const LONGEST_FIGHT: Written =
    unquoted("Infinity", 30.0, "up to {} seconds", "chosen here: the longest fight the simulator runs");
/// Bounty Hunter counts each enemy champion once.
pub const BOUNTIES: Written =
    Written { effect: "Treasure Hunter", value: 5.0, words: "each enemy champion", quoted: true, source: TEAM };
/// Gathering Storm has no last step; the sheets stop at an hour of game.
pub const STORM_STEPS: Written =
    unquoted("Gathering Storm", 6.0, "up to {} times", "chosen here: an hour of game");

pub const ALL: &[&Written] = &[
    &SPELLBLADE_WINDOW,
    &INTERVENTION_DELAY,
    &EXPLOSION_DELAY,
    &TRIUMPH_DELAY,
    &COMET_RADIUS,
    &AERY_AWAY,
    &ROCKETBELT_DASH,
    &SQUALL_RADIUS,
    &ENDURING_FULL_AT,
    &LIGHTSHIELD_EXCESS,
    &SEETHING_EVERY,
    &JUXTAPOSITION_EVERY,
    &CLAWING_HITS,
    &SKIPPER_EVERY,
    &BULLSEYE_REFUND,
    &MANAFLOW_CHAMPION,
    &ECLIPSE_HITS,
    &ELECTROCUTE_HITS,
    &CONQUEROR_STACKS,
    &CONQUEROR_RANGED_ATTACK,
    &JACK_FIRST,
    &JACK_SECOND,
    &SORCERY_REGEN,
    &HALF_HEALTH,
    &FROSTFIRE_TICK,
    &HATEFOG_TICK,
    &CONSONANCE_TICK,
    &CRACKED_FOR,
    &LONGEST_FIGHT,
    &BOUNTIES,
    &STORM_STEPS,
];
