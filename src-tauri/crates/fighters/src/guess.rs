//! Every figure the sheets do not give and somebody had to choose. Rules of thumb, not data: they
//! are all here so that they can be argued with, and none depends on a name.

/// A shield whose sheet gives no time. Most in the game last 2 to 4 seconds.
pub(crate) const SHIELD_SECONDS: f64 = 3.0;
/// A bonus, or attacks changed by an ability, with no time given.
pub(crate) const LASTING_SECONDS: f64 = 4.0;
/// A state (untargetable, invulnerable) with no time given: about one dash.
pub(crate) const STATE_SECONDS: f64 = 0.75;
/// A knock-up, knock-back or pull with no time given.
pub(crate) const DISPLACED_SECONDS: f64 = 0.5;
/// No knock-up, knock-back or pull lasts longer: a sheet that says so read the length of something
/// else, and an enemy held for a whole ultimate would decide every fight.
pub(crate) const LONGEST_DISPLACEMENT: f64 = 2.0;
/// How far a knock-back sends whom it hits. The sheets give none; those the texts and the records do
/// name go from 300 (Maokai) to 900 (Gragas), most of them between 450 and 600.
pub(crate) const PUSHED: f64 = 400.0;
/// A dash with no distance given.
pub(crate) const DASH: f64 = 350.0;
/// Move speed of the best boots, by which a dash they lengthen goes all the way.
pub(crate) const BEST_BOOTS: f64 = 65.0;
/// From the middle of one fighter to the middle of another who touches it.
pub(crate) const BODIES: f64 = 130.0;
/// Something that burns until switched off.
pub(crate) const TOGGLE_SECONDS: f64 = 2.0;
/// A wall that stays where it was put stops what comes through it only: with enemies on more than one
/// side, and free to walk around it, half of what is thrown. What is over within a second goes with
/// the champion and stops it all.
pub(crate) fn behind_a_wall(seconds: f64) -> f64 {
    seconds.min(1.0) + 0.5 * (seconds - 1.0).max(0.0)
}

/// A transformation with no time given lasts most of a fight.
pub(crate) const TRANSFORMED_SECONDS: f64 = 12.0;
/// A mark with no time given.
pub(crate) const MARK_SECONDS: f64 = 4.0;
/// Between two uses of something with no cooldown, on top of what it lasts.
pub(crate) const BETWEEN_USES: f64 = 4.0;
/// Loading an attack magazine again, for a champion whose sheet gives no time.
pub(crate) const RELOAD_SECONDS: f64 = 1.0;
/// How far an ability that covers the map can be counted on.
pub(crate) const FAR: f64 = 2500.0;

/// Enemies reached when they stand together.
pub(crate) const AREA_TARGETS: f64 = 2.5;
pub(crate) const CONE_TARGETS: f64 = 2.0;
pub(crate) const LINE_TARGETS: f64 = 1.5;
/// Enemies beside the target that a splash with no count of its own reaches.
pub(crate) const SPLASHED: f64 = 1.5;

/// Share of the best case an ability gets when the sheet gives only its best case.
pub(crate) const AT_BEST: f64 = 0.6;
/// Share of its most stacks a target has when an ability counts them.
pub(crate) const STACKS_HELD: f64 = 0.6;
/// Share of the time to its most that a key is held for, when holding only makes it hold or reach
/// more: halfway between a tap and all of it.
pub(crate) const CHARGE_HELD: f64 = 0.5;
/// Uses already counted toward a key that keeps them when a fight begins: one or none, half the time
/// each, since two arm it only for a moment.
pub(crate) const BANKED_USES: f64 = 0.5;
/// Share of a shield left when its owner would rather have the health.
pub(crate) const SHIELD_LEFT: f64 = 0.3;
/// Share of a fight left after something that takes its first few seconds.
pub(crate) const AFTER_WARMUP: f64 = 0.6;
/// The most damaging abilities a champion lands in a second, whatever the cooldowns say.
pub(crate) const MOST_HITS_PER_SECOND: f64 = 1.2;
/// Share of its cooldown an ability waits on average before it is used again and lands.
pub(crate) const USED_AGAIN: f64 = 0.8;

/// Share of the weapons that come back which the champion is there to catch.
pub(crate) const CAUGHT: f64 = 0.8;
/// Fights that a champion who hides by standing still starts from hiding.
pub(crate) const OUT_OF_HIDING: f64 = 0.5;

/// Fights that a champion whose count is never lost comes to with all of it.
pub(crate) const COMES_COUNTED: f64 = 0.75;
/// Takedowns made with one key in particular, of those of who has one that comes back for it.
pub(crate) const OWN_BLOW: f64 = 0.5;
/// Uses of something that a takedown makes last longer during which there is one.
pub(crate) const TAKEDOWN_MEANWHILE: f64 = 0.3;

/// Energy towards an Energized attack, of the 100 it takes: 6 an attack, and one for each 24 units
/// walked, which a fighter does for about a third of the time.
/// <https://wiki.leagueoflegends.com/en-us/Energized>
pub(crate) const ENERGY_PER_ATTACK: f64 = 6.0;
pub(crate) const ENERGY_PER_SECOND: f64 = 4.8;

/// Share of its health a fighter loses each second it is being hit.
pub(crate) const HEALTH_LOST_PER_SECOND: f64 = 0.1;
/// Health share under which a player presses a way out of the fight.
pub(crate) const WAY_OUT_BELOW: f64 = 0.35;
/// A shield against physical damage only counts for this share of itself.
pub(crate) const PHYSICAL_SHIELD: f64 = 0.6;
/// Stacks that magic damage taken leaves each second.
pub(crate) const HURT_STACKS_PER_SECOND: f64 = 0.8;
/// More hits than anyone takes while something that says no number holds.
pub(crate) const ALL_HITS: f64 = 100.0;
/// Longer than any fight.
pub(crate) const WHOLE_FIGHT: f64 = 60.0;
/// What works once and breaks is there for one fight of a match.
pub(crate) const USED_UP: f64 = 1500.0;
/// Size of an ordinary shield, as a share of whoever gains it.
pub(crate) const SHIELD_OF_HEALTH: f64 = 0.1;
/// Healing kept from the damage dealt since the last ally was helped.
pub(crate) const STORED_AT_LEVEL_1: f64 = 50.0;
pub(crate) const STORED_PER_LEVEL: f64 = 8.0;
/// Share of the attacks of a fight made once a load of a few attacks is full.
pub(crate) const STAYS_FULL: f64 = 0.75;

/// Of each hit, the most that points taken off it are worth: the champions whose texts name a limit
/// (Amumu, Fizz, Leona) have the same one.
pub(crate) const MOST_OF_A_HIT: f64 = 0.5;
