//! What 1000 gold of plain components is worth to four roles in the three scenes. Run in release:
//! `cargo test --release -p combat --test value_report -- --ignored --nocapture`

mod common;

use combat::{simulate_tuned, Fighter, Scene, Tuning};
use common::profiles::{
    assassin, bruiser, five, mage, marksman, protector, ARMOR, DAMAGE, HEALTH, POWER, RESIST,
    SPEED, TEMPO,
};
use common::Purchase;

type Sides = (Vec<Fighter>, Vec<Fighter>);

/// The scenes of one role, with the role first on my side.
fn scenes(role: usize) -> [(Scene, Sides); 3] {
    let alone = [marksman, mage, bruiser, protector][role]();
    // Marksman and protector share a lane; the others are alone in theirs.
    let lane = match role {
        0 => vec![marksman(), protector()],
        3 => vec![protector(), marksman()],
        _ => vec![alone.clone()],
    };
    let mut team = five();
    team.swap(0, role);
    [
        (Scene::Lane, (lane.clone(), lane)),
        (Scene::Encounter, (vec![alone], vec![assassin()])),
        (Scene::TeamFight, (team, five())),
    ]
}

/// The model as it grew: each stage adds one thing to the one before.
const STAGES: [&str; 4] = ["expected loss", "+ leaving", "+ dodging", "+ focus"];

/// The margin of `scene` with everything after `stage` left out.
fn staged(stage: usize, scene: Scene, mine: &[Fighter], theirs: &[Fighter]) -> f64 {
    let mut tuning = Tuning::default();
    if stage < 1 {
        tuning.escape = 0.0;
    }
    if stage < 3 {
        (tuning.focus_frail, tuning.focus_threat) = (0.0, 0.0);
        tuning.hold = 0.3;
    }
    let mut sides = [mine.to_vec(), theirs.to_vec()];
    if stage < 2 {
        let all = sides.iter_mut().flatten().flat_map(|f| &mut f.abilities);
        all.for_each(|ability| ability.aimed = false);
    }
    simulate_tuned(scene, &sides[0], &sides[1], &tuning).map_or(f64::NAN, |o| o.margin)
}

#[test]
#[ignore = "a measurement, not a check: run it in release"]
fn a_thousand_gold() {
    for (stage, what) in STAGES.iter().enumerate() {
        println!("## {what}");
        for (role, name) in ["marksman", "mage", "bruiser", "protector"]
            .iter()
            .enumerate()
        {
            let damage: Purchase = [DAMAGE, POWER, DAMAGE, POWER][role];
            for (scene, (mine, theirs)) in scenes(role) {
                let before = staged(stage, scene, &mine, &theirs);
                let worth = [HEALTH, ARMOR, RESIST, damage, TEMPO, SPEED].map(|(what, buy)| {
                    let mut bought = mine.clone();
                    buy(&mut bought[0]);
                    format!(
                        "{what} {:+.2}",
                        staged(stage, scene, &bought, &theirs) - before
                    )
                });
                println!(
                    "{name:9} {:10} margin {before:+6.2} | {}",
                    format!("{scene:?}"),
                    worth.join(", ")
                );
            }
        }
    }
}
