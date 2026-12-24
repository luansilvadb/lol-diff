//! Building the database from a fake network: the files written, the icons listed and the
//! progress reported.

mod common;

use std::sync::Mutex;

use gamedata_builder::assemble::{icon_downloads, items, runes, summoners, texts_of};
use gamedata_builder::database::{build_database, Options, Report};
use gamedata_builder::model::{latest_version, Locale};
use gamedata_builder::source::{Source, DDRAGON};

use serde_json::json;

use common::*;

fn build(source: &dyn Source, out: &std::path::Path, icons: bool) -> gamedata_builder::Result<(Report, Vec<String>)> {
    let steps = Mutex::new(Vec::new());
    let report = build_database(source, &Options { out, icons }, &|step| steps.lock().unwrap().push(step.to_string()))?;
    Ok((report, steps.into_inner().unwrap()))
}

#[test]
fn the_newest_data_dragon_version_is_used() {
    assert_eq!(latest_version(&network()).unwrap(), "15.9.1");
}

#[test]
fn a_database_is_written_with_texts_per_language_icons_and_its_meta() {
    let mut source = network();
    let out = folder("written");
    for url in [format!("{DDRAGON}/cdn/15.9.1/img/champion/Ahri.png"), format!("{DDRAGON}/cdn/img/perk-images/E.png")] {
        source.0.insert(url, "png".into());
    }
    let (report, steps) = build(&source, &out, true).unwrap();
    assert_eq!((report.meta.version.as_str(), report.meta.champions, report.meta.items), ("15.9.1", 1, 1));
    let names = |folder: &std::path::Path| {
        let entries = std::fs::read_dir(folder).unwrap().map(|entry| entry.unwrap().file_name().into_string().unwrap());
        let mut names: Vec<String> = entries.collect();
        names.sort();
        names
    };
    // These and nothing else.
    assert_eq!(names(&out), ["champions.json", "img", "items.json", "meta.json", "runes.json", "summoners.json", "texts"]);
    assert_eq!(names(&out.join("texts")), ["en.json", "pt-BR.json"]);
    assert_eq!(std::fs::read(out.join("img/champion/Ahri.png")).unwrap(), b"png");
    assert!(report.icon_files.iter().any(|f| f.url == format!("{DDRAGON}/cdn/img/perk-images/E.png")));
    // Every other icon is missing from this network: counted and listed, each with its URL.
    assert_eq!(report.failures.len(), report.icon_files.len() - 2);
    assert_eq!(report.meta.failures, Some(report.failures.len()));
    assert!(report.failures.iter().all(|failure| failure.contains(DDRAGON)));
    assert_eq!((steps[0].as_str(), steps.len() > 3), ("checking the newest version", true));
    let meta = std::fs::read_to_string(out.join("meta.json")).unwrap();
    assert!(meta.starts_with("{\n  \"schema\": 6,\n  \"version\": \"15.9.1\",\n  \"languages\": [\n    \"pt-BR\",\n    \"en\"\n  ],"));
}

#[test]
fn items_runes_and_summoner_spells_keep_what_the_app_uses() {
    let all = [("1001".to_string(), parsed_item(item())), ("20001".to_string(), parsed_item(item()))].into_iter().collect();
    let boots = &items(&all, &game_items(&[(1001, json!({}), "")]), &mut Vec::new()).unwrap().items;
    assert_eq!((boots.len(), boots[0].id, boots[0].category.as_str(), &boots[0].into), (1, 1001, "component", &vec![3006]));
    assert_eq!(runes(&parsed_runes()).shards.len(), 7);
    let flash = &summoners(&parsed_spells()).unwrap()[0];
    assert_eq!((flash.id, flash.key.as_str(), flash.name_en.as_str()), (4, "SummonerFlash", "Flash"));
    assert_eq!((flash.cooldown.as_str(), flash.icon.as_str()), ("300", "img/summoner/SummonerFlash.png"));
}

#[test]
fn texts_fall_back_to_english_and_icons_cover_every_record() {
    let en = Locale {
        champions: [("Ahri".to_string(), parsed_champion(champion()))].into_iter().collect(),
        items: [("1001".to_string(), parsed_item(item()))].into_iter().collect(),
        runes: parsed_runes(),
        summoners: parsed_spells(),
    };
    let bare = Locale { champions: Default::default(), items: Default::default(), runes: parsed_runes(), summoners: parsed_spells() };
    let passive = "<passive>Speed</passive><br>Faster.";
    let shop = items(&en.items, &game_items(&[(1001, json!({}), passive)]), &mut Vec::new()).unwrap();
    let ahri = "Ahri".to_string();
    let texts = texts_of(&bare, &en, &[&ahri], &shop.items, shop.effects.get("pt-BR")).unwrap();
    assert_eq!(texts.items[&1001].effects.as_ref().unwrap()[0].text, "Faster.");
    let shop = shop.items;
    assert_eq!(texts.champions["Ahri"].title, "the Nine-Tailed Fox");
    assert_eq!(texts.summoners["4"].name, "Flash");
    let runes = runes(&parsed_runes());
    let icons = icon_downloads("15.9.1", &[], &shop, &runes, &summoners(&parsed_spells()).unwrap());
    let mut expected = vec!["img/perk-images/Styles/7200_Domination.png".to_string(), "img/perk-images/E.png".into()];
    expected.extend(runes.shards.iter().map(|shard| shard.icon.clone()));
    expected.extend(["img/summoner/SummonerFlash.png".into(), "img/item/1001.png".into()]);
    assert_eq!(icons.iter().map(|icon| icon.rel.clone()).collect::<Vec<_>>(), expected);
}
