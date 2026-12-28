//! Building the database from a fake network: the patch it takes, the files written, the icons
//! listed and the progress reported.

mod common;

use std::sync::Mutex;

use gamedata_builder::database::{build_database, Report};
use gamedata_builder::kept;
use gamedata_builder::model::current_patch;
use gamedata_builder::source::Source;

use common::*;

fn build(source: &dyn Source, out: &std::path::Path, icons: bool) -> gamedata_builder::Result<(Report, Vec<String>)> {
    let steps = Mutex::new(Vec::new());
    let report = build_database(source, &options(out, icons), &|step| steps.lock().unwrap().push(step.to_string()))?;
    Ok((report, steps.into_inner().unwrap()))
}

#[test]
fn the_patch_is_the_one_latest_names_and_its_version_ends_in_one() {
    let patch = current_patch(&network()).unwrap();
    assert_eq!((patch.number.as_str(), patch.version.as_str()), ("15.9", "15.9.1"));
    let listed: Vec<String> = patch.listings.into_iter().map(|(url, _)| url).collect();
    assert_eq!(listed, watched("15.9"));
}

#[test]
fn a_database_is_written_with_texts_per_language_icons_and_its_meta() {
    let mut source = network();
    let out = folder("written");
    let portrait = client_url("15.9", "default", "champion-icons/103.png");
    let passive = format!("{HOST}/15.9/game/assets/characters/ahri/hud/icons2d/ahri_souleater2.png");
    for url in [&portrait, &passive] {
        source.0.insert(url.clone(), "png".into());
    }
    let (report, steps) = build(&source, &out, true).unwrap();
    assert_eq!((report.meta.version.as_str(), report.meta.champions, report.meta.items), ("15.9.1", 1, 1));
    assert_eq!(report.declared_items, [1001]);
    let names = |folder: &std::path::Path| {
        let entries = std::fs::read_dir(folder).unwrap().map(|entry| entry.unwrap().file_name().into_string().unwrap());
        let mut names: Vec<String> = entries.collect();
        names.sort();
        names
    };
    // These and nothing else.
    let mut expected = vec!["champions.json", "force.json", "gear.json", "img", "items.json", "kits.json", "meta.json", "runes.json", "strength.json", "summoners.json", "tested.json", "texts", "typical.json"];
    // Only once it was measured: a database is whole without it.
    if kept::PROGRESS.is_some() {
        let at = expected.iter().position(|name| *name > "progress.json").unwrap_or(expected.len());
        expected.insert(at, "progress.json");
    }
    assert_eq!(names(&out), expected);
    assert_eq!(std::fs::read(out.join("progress.json")).ok().as_deref(), kept::PROGRESS);
    assert_eq!(names(&out.join("texts")), ["en.json", "pt-BR.json"]);
    // Counted from real matches and kept with the code: they go in as they are.
    assert_eq!(std::fs::read(out.join("strength.json")).unwrap(), coach::draft::KEPT.as_bytes());
    assert_eq!(std::fs::read(out.join("tested.json")).unwrap(), coach::tested::KEPT.as_bytes());
    // Worked out by the engine and kept with the code too.
    assert_eq!(std::fs::read(out.join("force.json")).unwrap(), coach::force::KEPT.as_bytes());
    assert_eq!(std::fs::read(out.join("img/champion/Ahri.png")).unwrap(), b"png");
    // Every other icon is missing from this network: counted and listed, each with its URL.
    assert_eq!(report.failures.len(), report.icon_files.len() - 2);
    assert_eq!(report.meta.failures, Some(report.failures.len()));
    assert!(report.failures.iter().all(|failure| failure.contains(HOST)));
    assert_eq!((steps[0].as_str(), steps.len() > 3), ("checking the newest version", true));
    let meta = std::fs::read_to_string(out.join("meta.json")).unwrap();
    let rest = "\n  \"version\": \"15.9.1\",\n  \"languages\": [\n    \"pt-BR\",\n    \"en\"\n  ],";
    assert!(meta.starts_with(&format!("{{\n  \"schema\": {},{rest}", gamedata::SCHEMA)), "{meta}");
}

#[test]
fn every_record_names_its_icon_and_where_it_comes_from() {
    let (report, _) = build(&network(), &folder("icon-list"), false).unwrap();
    let client = format!("{HOST}/15.9/plugins/rcp-be-lol-game-data/global/default");
    let perk = |path: &str| client_url("15.9", "default", &format!("perk-images/{path}"));
    let spell = |key: &str| {
        (
            format!("{client}/assets/characters/ahri/hud/icons2d/ahri{}.png", key.to_lowercase()),
            format!("img/spell/Ahri{key}.png"),
        )
    };
    let mut expected = vec![
        (perk("styles/7200_domination.png"), "img/perk-images/Styles/7200_Domination.png".to_string()),
        (
            perk("styles/domination/electrocute/electrocute.png"),
            "img/perk-images/Styles/Domination/Electrocute/Electrocute.png".into(),
        ),
        (
            perk("statmods/statmodsadaptiveforceicon.png"),
            "img/perk-images/StatMods/StatModsAdaptiveForceIcon.png".into(),
        ),
        (format!("{client}/data/spells/icons2d/summoner_flash.png"), "img/summoner/SummonerFlash.png".into()),
        (client_url("15.9", "default", "champion-icons/103.png"), "img/champion/Ahri.png".into()),
        (
            format!("{HOST}/15.9/game/assets/characters/ahri/hud/icons2d/ahri_souleater2.png"),
            "img/passive/Ahri_SoulEater2.png".into(),
        ),
    ];
    expected.extend(["Q", "W", "E", "R"].map(spell));
    expected
        .push((format!("{client}/assets/items/icons2d/1001_class_t1_bootsofspeed.png"), "img/item/1001.png".into()));
    let listed: Vec<(String, String)> = report.icon_files.into_iter().map(|icon| (icon.url, icon.rel)).collect();
    assert_eq!(listed, expected);
}

// A PNG of colour type RGB that names a transparent colour; the checksums are not read.
fn keyed_png() -> Vec<u8> {
    let chunk = |name: &[u8], data: &[u8]| {
        [&u32::try_from(data.len()).unwrap().to_be_bytes()[..], name, data, &[0; 4]].concat()
    };
    let header = [0, 0, 0, 1, 0, 0, 0, 1, 8, 2, 0, 0, 0];
    let chunks =
        [chunk(b"IHDR", &header), chunk(b"tRNS", &[0, 1, 0, 1, 0, 1]), chunk(b"IDAT", b"x"), chunk(b"IEND", b"")];
    [b"\x89PNG\r\n\x1a\n".to_vec(), chunks.concat()].concat()
}

struct Pictures(FakeSource);

impl Source for Pictures {
    fn get(&self, url: &str) -> gamedata_builder::Result<Vec<u8>> {
        if url.split('?').next().unwrap_or(url).ends_with(".png") {
            return Ok(keyed_png());
        }
        self.0.get(url)
    }
}

#[test]
fn square_art_loses_its_transparent_colour_and_rune_pictures_keep_theirs() {
    let out = folder("color-key");
    build(&Pictures(network()), &out, true).unwrap();
    let keyed = |file: &str| std::fs::read(out.join(file)).unwrap().windows(4).any(|name| name == b"tRNS");
    assert!(!keyed("img/item/1001.png") && !keyed("img/spell/AhriQ.png") && !keyed("img/champion/Ahri.png"));
    assert!(keyed("img/perk-images/Styles/Domination/Electrocute/Electrocute.png"));
    let item = std::fs::read(out.join("img/item/1001.png")).unwrap();
    assert_eq!(item.len(), keyed_png().len() - 18, "only that chunk is gone");
}
