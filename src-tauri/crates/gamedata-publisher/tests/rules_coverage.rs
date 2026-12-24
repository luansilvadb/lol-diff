//! The coverage rule at its limit: how much optional data may go missing before a build is held.

mod common;

use gamedata::{Champion, ChampionScaling, ItemEffectText, OrderedMap};
use gamedata_publisher::engine::EngineReport;
use gamedata_publisher::validate::Database;

use common::Sample;

// Ten champions and forty items carrying every kind of optional data.
fn covered(sample: &Sample) -> Database {
    let mut db = sample.database();
    for champion in &mut db.champions {
        champion.position_rates = Some(OrderedMap::from([("TOP".to_string(), 3.0)]));
        champion.scaling = Some(ChampionScaling { ap: 60.0, ad: 0.0, attack: 0, on_hit: 0, attack_speed: 0, crit: 0, crit_chance: 0 });
        champion.positions = vec!["TOP".into(), "MIDDLE".into()];
        champion.archetypes = vec!["BURST".into()];
    }
    let amp = vec![ItemEffectText { name: "Amp".into(), text: "More damage.".into(), active: None }];
    for (_, texts) in &mut db.texts {
        texts.items.values_mut().for_each(|item| item.effects = Some(amp.clone()));
    }
    for item in &mut db.items {
        item.features.values = Some(OrderedMap::from([("amp".to_string(), 10.0)]));
    }
    db
}

fn coverage_lost(sample: &Sample, edit: impl FnOnce(&mut Database)) -> Vec<String> {
    let mut db = covered(sample);
    edit(&mut db);
    let verdict = sample.judge(&db, Some(&covered(sample)), &EngineReport::default());
    let lost = verdict.change.into_iter().filter(|reason| reason.code == "coverage-lost");
    lost.map(|reason| reason.detail).collect()
}

#[test]
fn optional_champion_data_lost_in_more_than_one_champion_in_ten() {
    let sample = Sample::new("change-coverage");
    type Lose = fn(&mut Champion);
    let losses: [(&str, Lose); 8] = [
        ("positionRates", |c| c.position_rates = None),
        ("positionRates", |c| c.position_rates = Some(OrderedMap::from([("TOP".to_string(), 0.0)]))),
        ("scaling", |c| c.scaling = None),
        ("scaling", |c| c.scaling.as_mut().unwrap().ap = 0.0),
        ("secondary positions", |c| c.positions.truncate(1)),
        ("archetypes", |c| c.archetypes = vec!["MAGE".into()]),
        ("archetypes", |c| c.archetypes.clear()),
        ("positionRates", |c| c.position_rates = Some(OrderedMap::new())),
    ];
    for (kind, lose) in losses {
        let first = |count: usize| coverage_lost(&sample, |db| db.champions.iter_mut().take(count).for_each(lose));
        assert_eq!(first(1), [""; 0], "{kind}");
        assert_eq!(first(2), [format!("champion {kind}: 2 of 10 lost it, such as C00, C01")]);
    }
}

// Each language's effects come from a string table of its own and are counted apart.
#[test]
fn optional_item_data_lost_in_more_than_one_item_in_ten() {
    let sample = Sample::new("change-item-coverage");
    type Lose = fn(&mut Database, usize);
    let losses: [(&str, Lose); 3] = [
        ("effect values", |db, count| db.items.iter_mut().take(count).for_each(|item| item.features.values = None)),
        ("pt-BR effects", |db, count| lose_effects(db, "pt-BR", count)),
        ("en effects", |db, count| lose_effects(db, "en", count)),
    ];
    for (kind, lose) in losses {
        let first = |count: usize| coverage_lost(&sample, |db| lose(db, count));
        assert_eq!(first(4), [""; 0], "{kind}");
        let held = first(5);
        assert!(held[0].starts_with(&format!("item {kind}: 5 of 40 lost it, such as Item 0, ")), "{held:?}");
    }
}

fn lose_effects(db: &mut Database, lang: &str, count: usize) {
    let (_, texts) = db.texts.iter_mut().find(|(known, _)| *known == lang).unwrap();
    texts.items.values_mut().take(count).for_each(|item| item.effects = None);
}

#[test]
fn records_that_are_gone_or_new_say_nothing_of_coverage() {
    let sample = Sample::new("change-coverage-records");
    let removed = coverage_lost(&sample, |db| db.champions.truncate(7));
    assert_eq!(removed, [""; 0]);
    let added = coverage_lost(&sample, |db| {
        let mut bare = db.champions[0].clone();
        (bare.id, bare.scaling, bare.position_rates) = ("New".into(), None, None);
        db.champions.extend([bare.clone(), bare]);
    });
    assert_eq!(added, [""; 0]);
}
