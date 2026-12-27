//! Whether what lasts some seconds acts for that long, however many fight and however long the steps
//! are: what one fighter puts must move as much with the usual steps as with ones a twentieth as long.

use combat::{
    simulate_with_steps, Ability, Aim, Contribution, Counted, Effect, Event, Fighter, Formula,
    Outcome, PacketEffect, Scene,
};

use super::dummy::{gunner, instant_bolt, packet, turret};

/// How many there are in each team, and how far off the usual steps may be, as a share of what is
/// measured. In a duel all that is put on someone starts one step late, with nothing to go by.
const LIMITS: [(usize, f64); 3] = [(1, 0.11), (3, 0.03), (5, 0.02)];

/// Shorter than any step of a large fight, about as long as one, and longer than all of them.
pub const SECONDS: [f64; 3] = [0.5, 1.5, 3.0];

/// Compares how much of what `read` tells is moved by what the first of `mine` is given with `put`.
pub fn acts_as_long(
    name: &str,
    (mine, theirs): (&Fighter, &Fighter),
    read: fn(&Outcome) -> f64,
    put: impl Fn(&mut Fighter, f64),
) {
    for seconds in SECONDS {
        for (size, limit) in LIMITS {
            let theirs = vec![theirs.clone(); size];
            let moved = |scale: f64| {
                let mut mine = vec![mine.clone(); size];
                let at = |mine: &[Fighter]| {
                    let outcome = simulate_with_steps(Scene::TeamFight, mine, &theirs, scale);
                    read(&outcome.unwrap_or_else(|error| panic!("{error}")))
                };
                let before = at(&mine);
                put(&mut mine[0], seconds);
                at(&mine) - before
            };
            let (usual, fine) = (moved(1.0), moved(0.05));
            assert!(
                fine != 0.0 && (usual / fine - 1.0).abs() <= limit,
                "{name}, {seconds} s, {size} a side: {usual:.2} for {fine:.2}"
            );
        }
    }
}

fn sum(of: &[Contribution], what: fn(&Contribution) -> f64) -> f64 {
    of.iter().map(what).sum()
}

pub fn dealt(outcome: &Outcome) -> f64 {
    sum(&outcome.mine, |c| c.damage_dealt)
}

/// Attacks and keys of the other side.
pub fn done(outcome: &Outcome) -> f64 {
    sum(&outcome.theirs, |c| c.attacks + c.casts)
}

/// What the other side gave back to itself.
pub fn healed(outcome: &Outcome) -> f64 {
    sum(&outcome.theirs, |c| c.damage_prevented)
}

/// By whoever puts it.
pub fn kept(outcome: &Outcome) -> f64 {
    outcome.mine[0].damage_prevented
}

pub fn taken(outcome: &Outcome) -> f64 {
    outcome.mine[0].damage_absorbed
}

/// Never falls and attacks once a second, from anywhere.
pub fn steady() -> Fighter {
    let mut fighter = turret();
    fighter.stats.health = 1.0e6;
    fighter
}

/// The same with a key as often, which does `damage`.
pub fn casting(damage: f64) -> Fighter {
    let mut fighter = gunner(1.0);
    fighter.stats.health = 1.0e6;
    fighter.abilities[0].packets[0].amount = Formula::flat(damage);
    fighter
}

/// Gives it a key that comes back every five seconds, for `also` to add to.
pub fn key(fighter: &mut Fighter, also: impl FnOnce(&mut Ability)) {
    let mut ability = instant_bolt(0.0, 5.0);
    ability.packets.clear();
    also(&mut ability);
    fighter.abilities.push(ability);
}

pub fn by_key(fighter: &mut Fighter, effect: PacketEffect, amount: f64, aim: Aim) {
    key(fighter, |key| {
        key.packets = vec![packet(effect, amount, aim)]
    });
}

pub fn on_attacks(fighter: &mut Fighter, effect: PacketEffect, amount: f64, aim: Aim) {
    let mut does = instant_bolt(0.0, 0.0);
    does.packets = vec![packet(effect, amount, aim)];
    fighter.effects.push(Effect::Triggered {
        on: Event::Counted(Counted::ATTACKS),
        when: Vec::new(),
        does: Box::new(does),
    });
}
