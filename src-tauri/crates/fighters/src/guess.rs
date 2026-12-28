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
/// name go from 300 (Maokai) to 900 (Gragas), most of them between 450 and 600. A drag that comes
/// after its key, from wherever its victim went meanwhile, goes no farther either.
pub(crate) const PUSHED: f64 = 400.0;
/// A dash with no distance given.
pub(crate) const DASH: f64 = 350.0;
/// Move speed of the best boots, by which a dash they lengthen goes all the way.
pub(crate) const BEST_BOOTS: f64 = 65.0;
/// From the middle of one fighter to the middle of another who touches it.
pub(crate) const BODIES: f64 = 130.0;
/// The dearest use of a key whose cost grows that a player still pays for, as a share of the whole
/// bar: past it they wait for the cost to come back down.
pub(crate) const DEAREST_OF_BAR: f64 = 0.2;
/// Share of casts after which the attack that gives something back gets in before the next one.
pub(crate) const WOVEN: f64 = 0.75;
/// Share of the bar that is missing when something gives back a share of what is missing.
pub(crate) const MANA_MISSING: f64 = 0.5;
/// Something that burns until switched off.
pub(crate) const TOGGLE_SECONDS: f64 = 2.0;
/// How far what harms all who are near reaches, where no sheet says: just past melee.
pub(crate) const AURA: f64 = 375.0;
/// A wall that stays where it was put stops what comes through it only: with enemies on more than one
/// side, and free to walk around it, half of what is thrown. What is over within a second goes with
/// the champion and stops it all.
pub(crate) fn behind_a_wall(seconds: f64) -> f64 {
    seconds.min(1.0) + 0.5 * (seconds - 1.0).max(0.0)
}

/// A transformation with no time given lasts most of a fight.
pub(crate) const TRANSFORMED_SECONDS: f64 = 12.0;
/// Minute by which whoever chooses a form for the rest of the match has done so.
pub(crate) const FORM_MINUTE: f64 = 12.0;
/// Health from items from which a build is a sturdy one, and goes with the sturdy form.
pub(crate) const STURDY_HEALTH: f64 = 700.0;
/// Ability power from which a build is one of magic, when it is also more than its bonus attack
/// damage.
pub(crate) const CASTER_POWER: f64 = 100.0;
/// Health from items, with less bonus attack damage than `LITTLE_ATTACK`, of a build that only
/// stands in the way.
pub(crate) const WALL_HEALTH: f64 = 1000.0;
pub(crate) const LITTLE_ATTACK: f64 = 60.0;
/// Share of fights that begin with a form a takedown gave in the one before still up: a quarter of
/// a player's serious fights come within 41 seconds of the last one (match data).
pub(crate) const FORM_KEPT: f64 = 0.25;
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

/// How often the blow that ends a stored heal finds a champion: the one who stored it was taking
/// hits, so someone is close.
pub(crate) const LAST_BLOW_LANDS: f64 = 0.8;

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
/// Fights that start with the champion out of sight, for one who can hide before them: what hiding
/// by standing still arms, and what a first blow from where nobody sees gets.
pub(crate) const OUT_OF_HIDING: f64 = 0.5;

/// Fights that a champion whose count is never lost comes to with all of it.
pub(crate) const COMES_COUNTED: f64 = 0.75;
/// Dashes of a key that gives more for going towards a champion that do go towards one: most fights
/// are fought facing it, and a dash sideways to it still counts.
pub(crate) const DASHES_TOWARD: f64 = 0.75;
/// Takedowns made with one key in particular, of those of who has one that comes back for it.
pub(crate) const OWN_BLOW: f64 = 0.5;
/// Uses of something that a takedown makes last longer during which there is one.
pub(crate) const TAKEDOWN_MEANWHILE: f64 = 0.3;

/// How often an ordinary player gets what an ability only does sometimes, by what it takes. In no
/// file and in no match the app keeps, which tell damage and not how it was dealt: chosen low, so
/// that nobody is picked for the best case, and the same for every champion.
///
/// Terrain where the enemy happens to be: a fight has a wall near for part of it, and who fears it
/// stands away from it.
pub(crate) const AGAINST_A_WALL: f64 = 0.3;
/// Terrain the champion brings along or carries its target to.
pub(crate) const AGAINST_A_CHOSEN_WALL: f64 = 0.5;
/// The middle, the edge or the tip, a third to half of the area.
pub(crate) const ON_THE_BEST_SPOT: f64 = 0.4;
/// Of the way from the least to the most of what grows with the distance.
pub(crate) const OF_THE_WAY: f64 = 0.4;
/// Another key of the champion first, on the same enemy.
pub(crate) const AFTER_ANOTHER_KEY: f64 = 0.6;
/// Of the moments when one of the two attacks of who swaps them serves better, those in which it
/// is the one in hand: an ordinary player is late to the swap now and then, or forgets it.
pub(crate) const SWAPS_RIGHT: f64 = 0.8;
/// A bar kept in its best part.
pub(crate) const IN_THE_BEST_STATE: f64 = 0.5;
/// In a fight somebody nearly always strikes who stands in it.
pub(crate) const STRUCK_MEANWHILE: f64 = 0.8;
/// A target that has turned away: one in three.
pub(crate) const FROM_BEHIND: f64 = 0.33;
/// Somebody else on the other side, or on the way.
pub(crate) const ANOTHER_BESIDE: f64 = 0.3;
/// Below the line of health its text gives, of those it is used on.
pub(crate) const WITH_LITTLE_HEALTH: f64 = 0.5;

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
/// Seconds between the ticks of damage that a sheet gives only as a whole over a while.
pub(crate) const DAMAGE_TICK: f64 = 0.5;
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

/// Takedowns a champion has in each minute of a match, on average: for the trophies of those that
/// count whom they took down.
pub(crate) const TAKEDOWNS_PER_MINUTE: f64 = 0.4;

/// Share of the fights in which the ultimate of an enemy that could be taken is in hand.
pub(crate) const HIJACKED_IN_HAND: f64 = 0.5;

/// Share of its uses that goes to an ally, for a key that could as well go to an enemy or stay with
/// its owner. No measure of it: half.
pub(crate) const ON_A_FRIEND: f64 = 0.5;
/// Share of the damage taken that a wall against projectiles keeps from those behind it: about half
/// of what a team deals flies, and an ally is behind it about half of the time.
pub(crate) const SCREENED: f64 = 0.25;
/// Allies one ability of a support touches: one with what is aimed at a friend, more with an area.
pub(crate) const ALLIES_TOUCHED: f64 = 1.5;
