//! What 1000 gold of plain components has to be worth to whom, for a shopper to choose well: the
//! prices are the game's, the fighters are made up.

mod common;

use combat::{Ability, Fighter, Scene, Slow};
use common::dummy::all_of;
use common::profiles::{
    assassin, blow, bruiser, five, mage, marksman, protector, shot, ARMOR, DAMAGE, HEALTH, POWER,
    RESIST, SPEED, TEMPO,
};
use common::{body, burst, gain, melee, ranged, Purchase};

const SCENES: [Scene; 3] = [Scene::Lane, Scene::Encounter, Scene::TeamFight];

fn worth(scene: Scene, mine: &[Fighter], theirs: &[Fighter], bought: Purchase) -> f64 {
    gain(scene, mine, theirs, bought.1)
}

/// The five, a third easier to bring down: as they come nobody falls in nine fights out of ten, and
/// where nobody is in danger health is worth nothing to whoever stands in front.
fn frail() -> Vec<Fighter> {
    let mut team = five();
    team.iter_mut().for_each(|one| one.stats.health *= 0.7);
    team
}

/// The five with this role first, which is the one that buys.
fn led_by(role: usize) -> Vec<Fighter> {
    let mut team = frail();
    team.swap(0, role);
    team
}

#[test]
fn behind_the_line_damage_pays_and_in_front_of_it_health_does() {
    let in_team = |role, bought| worth(Scene::TeamFight, &led_by(role), &frail(), bought);
    let done = all_of(&frail(), &frail()).mine;
    let all: f64 = done.iter().map(|c| c.damage_dealt).sum();
    for role in [0, 1] {
        let part = done[role].damage_dealt / all;
        assert!(part > 0.2, "role {role} does {part:.2} of the damage");
    }
    let (hurt, last) = (in_team(0, DAMAGE), in_team(0, HEALTH));
    assert!(hurt > 1.4 * last, "damage {hurt:.2}, health {last:.2}");
    // The mage has nothing to get away with, and an assassin after it. Over 44 000 real fights gold
    // spent on not dying does more for a mage than gold spent on power (0.26 ± 0.10 against
    // 0.06 ± 0.03 in the odds, for each thousand), so here power only has to be worth buying.
    let (hurt, last) = (in_team(1, POWER), in_team(1, HEALTH));
    assert!(hurt > 0.5 * last, "power {hurt:.2}, health {last:.2}");
    for other in [DAMAGE, TEMPO] {
        let less = in_team(1, other);
        assert!(hurt > 1.4 * less, "power {hurt:.2}, {} {less:.2}", other.0);
    }
    // The protector, first in the line and last in damage, whichever damage it buys.
    let last = in_team(3, HEALTH);
    for own in [POWER, DAMAGE, TEMPO] {
        let hurt = in_team(3, own);
        assert!(last > hurt, "{} {hurt:.2}, health {last:.2}", own.0);
    }
}

#[test]
fn health_nobody_reaches_is_worth_next_to_nothing() {
    // Two in front of the marksman, against three who have to walk up to whom they hit.
    let mine = [marksman(), bruiser(), protector()];
    let theirs = [bruiser(), bruiser(), protector()];
    let health = worth(Scene::TeamFight, &mine, &theirs, HEALTH);
    let damage = worth(Scene::TeamFight, &mine, &theirs, DAMAGE);
    assert!(health.abs() < 0.1, "health {health:.2}");
    assert!(
        damage > 5.0 * health,
        "health {health:.2}, damage {damage:.2}"
    );
}

#[test]
fn against_a_burst_defense_pays_when_it_saves() {
    let alone = [mage()];
    let gains = |damage: f64| {
        let foe = [burst(2000.0, damage)];
        [RESIST, HEALTH, POWER].map(|bought| worth(Scene::Encounter, &alone, &foe, bought))
    };
    // 1900 health behind 45 magic resist: the first burst kills by a hair, the second twice over.
    let [resist, health, power] = gains(2600.0);
    assert!(
        resist > 3.0 * power && health > 3.0 * power,
        "saved: resist {resist:.2}, health {health:.2}, power {power:.2}"
    );
    let [late_resist, late_health, _] = gains(6000.0);
    assert!(
        late_resist < 0.1 * resist && late_health < 0.1 * health,
        "dead anyway: resist {late_resist:.2}, health {late_health:.2}"
    );
}

#[test]
fn a_burst_mage_buys_power_against_tanks_too() {
    // Alone it never gets one low, and what nobody ends up missing is worth nothing.
    let mages = [mage(), mage()];
    let mut tank = protector();
    (tank.stats.health, tank.stats.armor, tank.stats.magic_resist) = (4500.0, 200.0, 150.0);
    for scene in SCENES {
        let power = worth(scene, &mages, std::slice::from_ref(&tank), POWER);
        let tempo = worth(scene, &mages, std::slice::from_ref(&tank), TEMPO);
        assert!(
            power > 1.5 * tempo,
            "{scene:?}: power {power:.2}, attack speed {tempo:.2}"
        );
    }
}

#[test]
fn speed_pays_most_against_skill_shots_and_whoever_has_to_reach() {
    let mut aimed = mage();
    aimed.abilities.truncate(3);
    let mut sure = aimed.clone();
    sure.abilities.iter_mut().for_each(|a| a.aimed = false);
    let shooter = ranged(2000.0, 110.0, 1.0, 550.0);
    for scene in SCENES {
        for me in [marksman(), bruiser(), mage()] {
            let me = [me];
            let dodging = worth(scene, &me, std::slice::from_ref(&aimed), SPEED);
            let standing = worth(scene, &me, std::slice::from_ref(&sure), SPEED);
            assert!(
                dodging > 0.12 && dodging > 1.5 * standing,
                "{scene:?}: skill shots {dodging:.2}, targeted {standing:.2}"
            );
        }
        // An ambush starts in reach, so there it only pays to get away: as much from either.
        if scene != Scene::Encounter {
            let mine = std::slice::from_ref(&shooter);
            let walker = worth(scene, mine, &[melee(2000.0, 110.0, 1.0)], SPEED);
            let reacher = worth(scene, mine, mine, SPEED);
            assert!(
                walker > 2.0 * reacher.max(0.0) && walker > 0.11,
                "{scene:?}: from a melee {walker:.2}, from a shooter {reacher:.2}"
            );
        }
    }
}

#[test]
fn holding_someone_helps_the_skill_shots_of_an_ally() {
    let kind = combat::DamageType::True;
    let mut sniper = body(1.0e6);
    sniper.stats.attack_range = 900.0;
    sniper.abilities = vec![shot(kind, 100.0, (0.0, 0.0), 2.0)];
    let mut sure = sniper.clone();
    sure.abilities = vec![blow(kind, 100.0, (0.0, 0.0), 2.0, 900.0)];
    let mut helper = body(1.0e6);
    helper.stats.attack_range = 900.0;
    helper.abilities = vec![Ability {
        packets: Vec::new(),
        ..blow(kind, 0.0, (0.0, 0.0), 3.0, 900.0)
    }];
    let mut slowing = helper.clone();
    slowing.abilities[0].slows = vec![Slow {
        share: 0.5,
        seconds: 2.0,
    }];
    let mut holding = helper.clone();
    holding.abilities[0].controls = vec![combat::Control {
        kind: combat::ControlKind::Root,
        seconds: 1.5,
    }];
    // Someone quick, who walks out of a fourth of them.
    let mut quick = body(1.0e6);
    quick.stats.move_speed = 480.0;
    let theirs = [quick];
    let hits = |shooter: &Fighter, ally: &Fighter| {
        all_of(&[shooter.clone(), ally.clone()], &theirs).mine[0].damage_dealt
    };
    let free = hits(&sniper, &helper);
    assert!(hits(&sniper, &slowing) > 1.1 * free);
    assert!(hits(&sniper, &holding) > 1.1 * free);
    // What cannot be walked out of lands the same.
    assert_eq!(hits(&sure, &helper), hits(&sure, &holding));
}

#[test]
fn living_longer_pays_by_the_damage_done_meanwhile() {
    // The same health on whoever hurts and on whoever does not, both about to be killed.
    let foe = [assassin()];
    let mut idle = marksman();
    idle.stats.attack_speed = 0.0;
    idle.abilities.clear();
    for bought in [HEALTH, ARMOR] {
        let hurting = worth(Scene::Encounter, &[marksman()], &foe, bought);
        let harmless = worth(Scene::Encounter, &[idle.clone()], &foe, bought);
        assert!(
            hurting > harmless + 0.3,
            "{}: hurting {hurting:.2}, harmless {harmless:.2}",
            bought.0
        );
    }
}
