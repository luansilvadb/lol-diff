//! The published contract: the field names on the wire, the paths a manifest may name and what
//! counts as the same database.

use gamedata::cdn::{
    check_path, content_listing, file_path, in_format, index_path, manifest_path, ContractError, FileEntry, Index,
    Manifest,
};
use gamedata::{DbMeta, SCHEMA};

fn entry(path: &str, byte: char) -> FileEntry {
    FileEntry { path: path.into(), sha256: byte.to_string().repeat(64), size: 3 }
}

#[test]
fn the_index_has_the_wire_names_and_says_null_when_nothing_is_held() {
    let rest = r#""release":2,"patch":"16.24.1","publishedAt":"a","checkedAt":"b","held":null}"#;
    let text = format!(r#"{{"format":{SCHEMA},{rest}"#);
    let index: Index = serde_json::from_str(&text).unwrap();
    assert_eq!(serde_json::to_string(&index).unwrap(), text);
    let held = r#"{"patch":"16.25.1","since":"c","reasons":[{"code":"new-code","detail":"d"}]}"#;
    let index: Index = serde_json::from_str(&text.replace("null", held)).unwrap();
    assert_eq!(index.held.unwrap().reasons[0].code, "new-code");
}

#[test]
fn files_are_found_by_format_and_hash() {
    let folder = format!("v{SCHEMA}");
    assert_eq!(index_path(), format!("{folder}/index.json"));
    assert_eq!(manifest_path(12), format!("{folder}/manifests/12.json"));
    assert_eq!(file_path(&entry("img/item/1001.PNG", 'a')), format!("{folder}/files/{}.png", "a".repeat(64)));
    assert_eq!(file_path(&entry("noext", 'b')), format!("{folder}/files/{}", "b".repeat(64)));
    assert_eq!(in_format(&manifest_path(12), SCHEMA - 1), format!("v{}/manifests/12.json", SCHEMA - 1));
    assert_eq!(in_format("robot/v0/state.json", 0), "robot/v0/state.json");
}

#[test]
fn only_plain_relative_paths_are_accepted() {
    for good in ["meta.json", "img/item/1001.png", "texts/pt-BR.json", "img/a b/c_(1).png"] {
        assert_eq!(check_path(good), Ok(()), "{good}");
    }
    let bad = [
        "", "/etc/passwd", "../x", "a/../x", "a/./x", "a//b", "a/", "C:/x", "c:x", "a\\..\\b", "\\\\host\\share",
        "a/.. /x", "a./b", "a /b", "x\u{0}y", "a\nb", "con", "img/NUL.png", "a/b:stream", "a?b", "a*",
    ];
    for path in bad {
        assert_eq!(check_path(path), Err(ContractError::Path(path.into())), "{path:?}");
    }
}

#[test]
fn a_manifest_with_an_unsafe_path_a_bad_hash_or_a_repeated_path_is_refused() {
    let manifest = |files| Manifest { format: SCHEMA, release: 1, patch: "p".into(), published_at: "t".into(), files };
    assert_eq!(manifest(vec![entry("a.json", 'a'), entry("b.json", 'b')]).check(), Ok(()));
    assert!(matches!(manifest(vec![entry("../a", 'a')]).check(), Err(ContractError::Path(_))));
    assert!(matches!(manifest(vec![entry("a", 'G')]).check(), Err(ContractError::Hash(_))));
    assert!(matches!(manifest(vec![entry("a", 'a'), entry("A", 'b')]).check(), Err(ContractError::Duplicate(_))));
    let former = Manifest { format: SCHEMA - 1, ..manifest(vec![]) };
    assert_eq!(former.check(), Err(ContractError::Format(SCHEMA - 1)));
    assert_eq!(former.check_as(SCHEMA - 1), Ok(()));
}

#[test]
fn only_the_clock_of_meta_json_does_not_make_a_new_database() {
    let meta = |built_at: &str, items| DbMeta {
        schema: Some(SCHEMA),
        version: "1.1.1".into(),
        languages: None,
        built_at: built_at.into(),
        champions: 1,
        items,
        failures: Some(0),
    };
    let first = [entry("items.json", 'a'), entry("meta.json", 'b')];
    let later = [entry("meta.json", 'c'), entry("items.json", 'a')];
    assert_eq!(content_listing(&first, &meta("monday", 2)), content_listing(&later, &meta("friday", 2)));
    assert_ne!(content_listing(&first, &meta("monday", 2)), content_listing(&first, &meta("monday", 3)));
    let changed = [entry("items.json", 'd'), entry("meta.json", 'b')];
    assert_ne!(content_listing(&first, &meta("monday", 2)), content_listing(&changed, &meta("monday", 2)));
}
