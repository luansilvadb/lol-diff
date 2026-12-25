use std::fs;
use std::path::{Path, PathBuf};

use super::remove;

const OLD_BASE: [&str; 9] = [
    "meta.json", "champions.json", "items.json", "runes.json", "summoners.json", "items.tmp-write", "texts/en.json",
    "img/champion/Annie.png", "img/perk-images/Styles/Domination/Electrocute/Electrocute.png",
];

/// A data folder with `files`, under `target/`.
fn data_folder(name: &str, files: &[&str]) -> PathBuf {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("target").join("test-legacy").join(name);
    let _ = fs::remove_dir_all(&root);
    for file in files {
        let path = root.join(file);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, if file.ends_with("meta.json") { r#"{"version":"16.1.1"}"# } else { "[]" }).unwrap();
    }
    root
}

fn under(folder: &str, files: &[&str]) -> Vec<String> {
    files.iter().map(|file| format!("{folder}/{file}")).collect()
}

fn all(files: &[String]) -> Vec<&str> {
    files.iter().map(String::as_str).collect()
}

/// What a build that stopped had written: the texts, then the icons, then these files, meta.json
/// last of all.
const HALF_BUILT: [&[&str]; 4] = [
    &["texts/pt-BR.tmp-write"],
    &["texts/pt-BR.json", "texts/en.json", "img/champion/Annie.png", "img/passive/Annie_Passive.png"],
    &[
        "texts/pl.json", "img/spell/AnnieQ.png", "img/item/1001.png", "img/summoner/SummonerFlash.png",
        "img/perk-images/Styles/7200_Domination.png", "img/perk-images/Styles/Domination/Electrocute/Electrocute.png",
        // Data Dragon keeps a few runes' icons right in their tree's folder.
        "img/perk-images/Styles/Precision/Triumph.png",
        "img/perk-images/StatMods/StatModsAdaptiveForceIcon.png", "champions.json", "runes.tmp-write",
    ],
    &["champions.json", "items.json", "runes.json", "summoners.json", "meta.tmp-write", "texts/en.json"],
];

#[test]
fn a_build_that_stopped_half_way_goes_and_the_same_under_another_name_stays() {
    for (number, stopped) in HALF_BUILT.iter().enumerate() {
        let mut files = under("data-tmp", stopped);
        let mut kept = under("data", stopped);
        kept.extend(under("data-tmp2", stopped));
        files.extend(kept.clone());
        let root = data_folder(&format!("half-{number}"), &all(&files));

        remove(&root);

        assert!(!root.join("data-tmp").exists(), "{number}");
        for file in kept {
            assert!(root.join(&file).is_file(), "{number}: {file}");
        }
    }
    // Stopped before its first file.
    let root = data_folder("half-folders", &["settings.json"]);
    fs::create_dir_all(root.join("data-tmp").join("texts")).unwrap();
    remove(&root);
    assert!(!root.join("data-tmp").exists());
}

#[test]
fn a_half_built_folder_with_anything_the_builder_did_not_write_stays_whole() {
    let strangers = [
        "notes.txt", "backup.json", "champions.bak", "gamedata/x.json", "texts/de.json", "texts/a.png", "texts/old/en.json",
        "img/a.png", "img/mine/a.png", "img/champion/notes.txt", "img/champion/mine/a.png", "img/perk-images/a.png",
        "img/perk-images/mine/a.png", "img/perk-images/StatMods/mine/a.png", "img/perk-images/Styles/notes.txt",
        // A folder deeper than a rune's own, where the builder never made one.
        "img/perk-images/Styles/Domination/Electrocute/mine/a.png",
    ];
    for (number, stranger) in strangers.iter().enumerate() {
        let files = under("data-tmp", &["texts/en.json", "img/champion/Annie.png", stranger]);
        let root = data_folder(&format!("half-stranger-{number}"), &all(&files));

        remove(&root);

        for file in &files {
            assert!(root.join(file).is_file(), "{stranger}: {file}");
        }
    }
}

#[test]
fn the_old_base_and_its_unfinished_build_go_and_nothing_else_does() {
    let mut files = under("data", &OLD_BASE);
    files.extend(under("data-tmp", &OLD_BASE));
    let kept = ["settings.json", "profiles/abc/matches.json", "gamedata/3/meta.json", "webview/x"];
    files.extend(kept.iter().map(ToString::to_string));
    let root = data_folder("old", &all(&files));

    remove(&root);

    assert!(!root.join("data").exists() && !root.join("data-tmp").exists());
    for file in kept {
        assert!(root.join(file).is_file(), "{file}");
    }
}

#[test]
fn anything_unexpected_leaves_the_folder_as_it_is() {
    let strangers = [
        "notes.txt", "settings.json", "profiles/abc.json", "img/champion/notes.txt", "texts/old/en.json", "texts/a.png",
    ];
    for (number, stranger) in strangers.iter().enumerate() {
        let mut files = under("data", &OLD_BASE);
        files.push(format!("data/{stranger}"));
        let root = data_folder(&format!("stranger-{number}"), &all(&files));

        remove(&root);

        for file in &files {
            assert!(root.join(file).is_file(), "{stranger}: {file}");
        }
    }
}

#[test]
fn a_folder_without_meta_and_champions_is_not_an_old_base() {
    for missing in ["meta.json", "champions.json"] {
        let files: Vec<String> = under("data", &OLD_BASE).into_iter().filter(|file| !file.ends_with(missing)).collect();
        let root = data_folder(&format!("without-{missing}"), &all(&files));

        remove(&root);

        assert!(root.join("data").join("items.json").is_file(), "{missing}");
    }
    // A meta.json of something else.
    let root = data_folder("other-meta", &["data/champions.json"]);
    fs::write(root.join("data").join("meta.json"), "{}").unwrap();
    remove(&root);
    assert!(root.join("data").join("champions.json").is_file());
}

/// A junction needs no special rights, unlike a symbolic link.
#[cfg(windows)]
fn junction(link: &Path, target: &Path) {
    let made = std::process::Command::new("cmd").args(["/c", "mklink", "/J"]).arg(link).arg(target).output().unwrap();
    assert!(made.status.success(), "{}", String::from_utf8_lossy(&made.stdout));
}

#[cfg(windows)]
#[test]
fn a_link_is_neither_followed_nor_removed() {
    let root = data_folder("junction-inside", &all(&under("data", &OLD_BASE)));
    let outside = data_folder("junction-outside", &["mine.png"]);
    junction(&root.join("data").join("img").join("mine"), &outside);
    remove(&root);
    assert!(outside.join("mine.png").is_file());
    assert!(root.join("data").join("meta.json").is_file());

    // The data folder itself being a link to a base somewhere else.
    let elsewhere = data_folder("junction-base", &all(&under("data", &OLD_BASE)));
    let root = data_folder("junction-root", &["settings.json"]);
    junction(&root.join("data"), &elsewhere.join("data"));
    remove(&root);
    assert!(elsewhere.join("data").join("meta.json").is_file());

    // A half built folder, with a link where the builder had a folder of its own.
    let outside = data_folder("junction-half-outside", &["mine.png"]);
    let root = data_folder("junction-half", &["data-tmp/texts/en.json", "data-tmp/img/item/1001.png"]);
    junction(&root.join("data-tmp").join("img").join("champion"), &outside);
    remove(&root);
    assert!(outside.join("mine.png").is_file());
    assert!(root.join("data-tmp").join("texts").join("en.json").is_file());

    // A link named as a file the builder wrote is still a link, and the folder stays.
    let root = data_folder("junction-named", &["data-tmp/texts/en.json", "data-tmp/img/item/1001.png"]);
    junction(&root.join("data-tmp").join("img").join("item").join("1002.png"), &outside);
    remove(&root);
    assert!(outside.join("mine.png").is_file());
    assert!(root.join("data-tmp").join("img").join("item").join("1001.png").is_file());

    // data-tmp itself being a link to a half built folder somewhere else.
    let elsewhere = data_folder("junction-half-target", &["data-tmp/texts/en.json"]);
    let root = data_folder("junction-half-root", &["settings.json"]);
    junction(&root.join("data-tmp"), &elsewhere.join("data-tmp"));
    remove(&root);
    assert!(elsewhere.join("data-tmp").join("texts").join("en.json").is_file());
    assert!(root.join("data-tmp").exists());
}
