//! Combos of champions, worked out by hand from the wiki's figures (patch 16.24): level 11, Q at
//! 5, W at 1, E at 3 and R at 2, on 3000 health with 100 armor and 50 magic resistance.

mod common;

use combat::Effect;
use common::{after, at_11, cast, close, fighter, on, struck, TEN_LEVELS};
use fighters::Person;

/// Q, W, E or R by its place.
const Q: usize = 0;
const W: usize = 1;
const E: usize = 2;
const R: usize = 3;

#[test]
fn lux_binds_bursts_and_fires() {
    // With Rabadon: 169 ability power.
    let lux = fighter(&at_11("Lux"), &["Rabadon's Deathcap"]);
    let power = 130.0 * 1.3;
    // Q 240 + 75%, E 165 + 80%, R 400 + 120%, and the light R sets off, 130 at 11 + 35%.
    let magic = (240.0 + 0.75 * power) + (165.0 + 0.80 * power) + (400.0 + 1.20 * power) + (130.0 + 0.35 * power);
    let light = lux.effects.iter().find_map(|effect| match effect {
        Effect::Mark { hits, .. } => Some(struck(&lux, hits)),
        _ => None,
    });
    let found: f64 = [Q, E, R].iter().map(|&key| after(cast(&lux, &lux.abilities[key]))).sum();
    close(found + after(light.expect("her light marks")), magic / 1.5);
}

#[test]
fn diana_strikes_dashes_and_cleaves() {
    let diana = fighter(&at_11("Diana"), &["Lich Bane"]);
    let power = 100.0;
    // Q 210 + 70%, W three orbs of 20 + 18%, E 90 + 60%, R 300 + 60%.
    let magic = (210.0 + 0.7 * power) + 3.0 * (20.0 + 0.18 * power) + (90.0 + 0.6 * power) + (300.0 + 0.6 * power);
    let found: f64 = [Q, W, E, R].iter().map(|&key| after(cast(&diana, &diana.abilities[key]))).sum();
    close(found, magic / 1.5);
    // Every third attack: 20, +5 up to level 6, then +10 up to 11; 50% of the ability power.
    let cleave = diana.effects.iter().find_map(|effect| match effect {
        Effect::EveryNth { every: 3, hits, .. } => Some(struck(&diana, hits)[1]),
        _ => None,
    });
    close(cleave.expect("the third attack cleaves"), 20.0 + 5.0 * 5.0 + 10.0 * 5.0 + 0.5 * power);
}

#[test]
fn viktor_siphons_and_brings_the_storm() {
    // Before any fragment: his keys are as they start.
    let counters = vec![("HexFragments".into(), 0.0)];
    let viktor = fighter(&Person { counters, ..at_11("Viktor") }, &["Lich Bane"]);
    let power = 100.0;
    // Q 120 + 40% and the attack after it, 120 + 50% + all the attack damage as magic, in the
    // place of a physical one.
    let q = cast(&viktor, &viktor.abilities[Q]);
    close(q[1], (120.0 + 0.4 * power) + (120.0 + 0.5 * power));
    // E 150 + 50%; R 175 + 60% and six ticks of 105 + 35%.
    close(cast(&viktor, &viktor.abilities[E])[1], 150.0 + 0.5 * power);
    let storm = (175.0 + 0.6 * power) + 6.0 * (105.0 + 0.35 * power);
    close(after(cast(&viktor, &viktor.abilities[R])), storm / 1.5);
}

#[test]
fn caitlyn_fires_nets_and_takes_the_headshot() {
    let caitlyn = fighter(&at_11("Caitlyn"), &["Infinity Edge"]);
    let attack = 62.0 + 3.8 * TEN_LEVELS + 75.0;
    // Q 230 + 205%.
    close(cast(&caitlyn, &caitlyn.abilities[Q])[0], 230.0 + 2.05 * attack);
    // A headshot at 11: 70%, and 80% more by the chance times what criticals add (130%).
    let headshot = caitlyn.effects.iter().find_map(|effect| match effect {
        Effect::EveryNth { every: 6, hits, .. } => Some(struck(&caitlyn, hits)[0]),
        _ => None,
    });
    close(headshot.expect("one attack in six"), attack * (0.70 + 0.80 * 0.25 * 1.3));
    // R 475 + 100% of the bonus, and 30% more by the same rule.
    let shot = 475.0 + 75.0;
    close(cast(&caitlyn, &caitlyn.abilities[R])[0], shot * (1.0 + 0.30 * 0.25 * 1.3));
}

#[test]
fn vayne_tumbles_and_lands_three_bolts() {
    let vayne = fighter(&at_11("Vayne"), &["Blade of The Ruined King"]);
    let attack = 60.0 + 2.35 * TEN_LEVELS + 40.0;
    // Q at 5: 125% of the attack damage on the next attack.
    let tumble = cast(&vayne, &vayne.abilities[Q])[0];
    close(tumble, 1.25 * attack);
    // Three hits take 4% of the maximum health at the first rank, as true damage.
    let bolts = vayne.effects.iter().find_map(|effect| match effect {
        Effect::EveryNth { every: 3, per_target: true, hits, .. } => Some(struck(&vayne, hits)[2]),
        _ => None,
    });
    let bolts = bolts.expect("the third hit");
    close(bolts, 0.04 * 3000.0);
    // Three attacks, a tumble and the bolts on the target, without the on-hit of the sword.
    close(after([3.0 * attack + tumble, 0.0, bolts]), (3.0 + 1.25) * attack / 2.0 + 120.0);
}

#[test]
fn draven_throws_axes_that_deal_60_and_115_percent() {
    let draven = fighter(&at_11("Draven"), &["Infinity Edge"]);
    let axes = draven.effects.iter().find_map(|effect| match effect {
        Effect::Armed { held, hits, .. } => Some((*held, struck(&draven, hits)[0])),
        _ => None,
    });
    let (held, each) = axes.expect("he throws axes");
    assert_eq!(held, 2);
    close(each, 60.0 + 1.15 * 75.0);
    // The key itself deals nothing: every axe is counted where it is thrown.
    close(after(cast(&draven, &draven.abilities[Q])) + 1.0, 1.0);
}

#[test]
fn kalista_pierces_and_rends() {
    let kalista = fighter(&at_11("Kalista"), &["Blade of The Ruined King"]);
    let attack = 57.0 + 4.75 * TEN_LEVELS + 40.0;
    // Q 270 + 105%.
    close(cast(&kalista, &kalista.abilities[Q])[0], 270.0 + 1.05 * attack);
    // Six spears pulled out: the first and five more.
    let rend = kalista.effects.iter().find_map(|effect| match effect {
        Effect::Stored { first, each, .. } => Some(struck(&kalista, first)[0] + 5.0 * struck(&kalista, each)[0]),
        _ => None,
    });
    // At the third rank: 25 + 70%, and 21 + 35% for each further one.
    close(rend.expect("spears stay in"), (25.0 + 0.7 * attack) + 5.0 * (21.0 + 0.35 * attack));
}

#[test]
fn ezreal_marks_shoots_and_fires_the_barrage() {
    let ezreal = fighter(&at_11("Ezreal"), &["Trinity Force"]);
    let attack = 60.0 + 3.75 * TEN_LEVELS + 36.0;
    // Q 120 + 130%; the mark of W at 1: 80 + 115% of the bonus.
    close(cast(&ezreal, &ezreal.abilities[Q])[0], 120.0 + 1.3 * attack);
    assert!(ezreal.abilities[Q].on_hit > 0.99, "Q carries on-hit effects");
    let flux = ezreal.effects.iter().find_map(|effect| match effect {
        Effect::Mark { hits, .. } => Some(struck(&ezreal, hits)[1]),
        _ => None,
    });
    close(flux.expect("W marks"), 80.0 + 1.15 * 36.0);
    // R 600 + 110% of the bonus.
    close(cast(&ezreal, &ezreal.abilities[R])[1], 600.0 + 1.1 * 36.0);
    let refund = ezreal.abilities[Q].packets.iter().find_map(|packet| match packet.effect {
        combat::PacketEffect::Refund { share: false, .. } => Some(on(&ezreal, &packet.amount)),
        _ => None,
    });
    close(refund.expect("a hit gives time back"), 1.5);
}
