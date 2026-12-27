//! The base on screen in one language as one JSON answer, put together from its files as they are
//! so that nothing is parsed and written again, with the boots that are finished ones (a rule of
//! the engine the windows follow the running match by).

use serde::de::IgnoredAny;

use super::state::Shown;
use crate::error::Result;

/// A base is whole without `force`: the screen it feeds is not offered then.
const DATA: [&str; 5] = ["meta", "champions", "items", "runes", "summoners"];
/// Used when the base has no texts in the language asked for.
const FALLBACK_TEXTS: &str = "texts/en.json";
/// How far the engine has come against the builds people make: older bases lack it.
const PROGRESS: &str = "progress.json";

/// A file the manifest does not list is null.
fn file(shown: &Shown, path: &str) -> Result<String> {
    if !shown.files.iter().any(|listed| listed == path) {
        return Ok("null".to_string());
    }
    Ok(std::fs::read_to_string(shown.dir.join(path))?)
}

/// A file the app does without: null also when it cannot be read, or would break the whole answer.
fn optional(shown: &Shown, path: &str) -> String {
    let text = file(shown, path).unwrap_or_default();
    let reads = serde_json::from_str::<IgnoredAny>(&text).is_ok();
    if reads { text } else { "null".to_string() }
}

pub fn payload(shown: &Shown, lang: &str, finished_boots: &[u32]) -> Result<String> {
    let dir = serde_json::to_string(&shown.dir.to_string_lossy())?;
    let mut body = format!("{{\"release\":{},\"revision\":{},\"dir\":{dir}", shown.release, shown.revision);
    body += &format!(",\"finishedBoots\":{}", serde_json::to_string(finished_boots)?);
    for name in DATA {
        body += &format!(",\"{name}\":{}", file(shown, &format!("{name}.json"))?);
    }
    body += &format!(",\"force\":{}", optional(shown, "force.json"));
    body += &format!(",\"progress\":{}", optional(shown, PROGRESS));
    // Only a path the manifest lists is read, whatever the window sends.
    let asked = format!("texts/{lang}.json");
    let texts = if shown.files.contains(&asked) { asked.as_str() } else { FALLBACK_TEXTS };
    body += &format!(",\"texts\":{}}}", file(shown, texts)?);
    Ok(body)
}

#[cfg(test)]
mod tests {
    use std::fs;

    use serde_json::{json, Value};

    use super::*;

    fn shown(name: &str, files: &[(&str, &str)]) -> Shown {
        let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("target").join("test-payload").join(name);
        let _ = fs::remove_dir_all(&dir);
        for (path, content) in files {
            fs::create_dir_all(dir.join(path).parent().unwrap()).unwrap();
            fs::write(dir.join(path), content).unwrap();
        }
        let files = files.iter().map(|(path, _)| path.to_string()).collect();
        Shown { dir, release: 7, revision: 2, files }
    }

    fn read(shown: &Shown, lang: &str) -> Value {
        serde_json::from_str(&payload(shown, lang, &[3006, 3013]).unwrap()).unwrap()
    }

    #[test]
    fn everything_comes_in_one_answer_in_the_language_asked_for() {
        let base = shown("all", &[
            ("meta.json", "{\"version\":\"16.1.1\"}\n"), ("champions.json", "[1]"), ("items.json", "[2]"),
            ("runes.json", "{}"), ("summoners.json", "[3]"), ("texts/en.json", "\"en\""), ("texts/pt-BR.json", "\"pt\""),
        ]);
        let answer = read(&base, "pt-BR");
        assert_eq!(answer["release"], 7);
        assert_eq!(answer["revision"], 2);
        assert_eq!(answer["dir"], base.dir.to_string_lossy().as_ref());
        assert_eq!(answer["meta"], json!({ "version": "16.1.1" }));
        assert_eq!(answer["finishedBoots"], json!([3006, 3013]));
        assert_eq!((&answer["champions"], &answer["texts"]), (&json!([1]), &json!("pt")));
    }

    #[test]
    fn the_force_of_the_champions_goes_along_when_the_base_has_it() {
        let without = shown("no-force", &[("champions.json", "[1]"), ("texts/en.json", "\"en\"")]);
        let with = shown("force", &[("champions.json", "[1]"), ("force.json", "{\"fights\":9}"), ("texts/en.json", "\"en\"")]);
        assert_eq!(read(&without, "en")["force"], Value::Null);
        assert_eq!(read(&without, "en")["champions"], json!([1]));
        assert_eq!(read(&with, "en")["force"], json!({ "fights": 9 }));
    }

    #[test]
    fn how_far_the_engine_has_come_is_sent_when_there_is_any() {
        let written = ("progress.json", "{\"readings\":[]}\n");
        assert_eq!(read(&shown("measured", &[written]), "en")["progress"], json!({ "readings": [] }));
        assert_eq!(read(&shown("unmeasured", &[("champions.json", "[1]")]), "en")["progress"], Value::Null);
    }

    #[test]
    fn a_broken_file_the_app_does_without_does_not_break_the_answer() {
        let base = shown("broken", &[("champions.json", "[1]"), ("progress.json", "{\"readings\":[")]);
        assert_eq!(read(&base, "en")["progress"], Value::Null);
        assert_eq!(read(&base, "en")["champions"], json!([1]));
        fs::remove_file(base.dir.join("progress.json")).unwrap();
        assert_eq!(read(&base, "en")["champions"], json!([1]));
    }

    #[test]
    fn a_broken_force_file_does_not_break_the_answer() {
        let base = shown("broken-force", &[("champions.json", "[1]"), ("force.json", "{\"fights\":" )]);
        let answer = read(&base, "en");
        assert_eq!(answer["force"], Value::Null);
        assert_eq!(answer["champions"], json!([1]));
    }

    #[test]
    fn two_broken_optional_files_leave_the_rest_of_the_answer() {
        let base = shown("both-broken", &[
            ("champions.json", "[1]"), ("force.json", "{\"fights\":"), ("progress.json", "{\"readings\":["),
        ]);
        let answer = read(&base, "en");
        assert_eq!((answer["force"].clone(), answer["progress"].clone()), (Value::Null, Value::Null));
        assert_eq!(answer["champions"], json!([1]));
    }

    #[test]
    fn force_and_progress_go_together_alone_or_not_at_all() {
        let (force, progress) = (("force.json", "{\"fights\":9}"), ("progress.json", "{\"readings\":[]}"));
        let cases = [
            ("both", vec![force, progress]),
            ("only-force", vec![force]),
            ("only-progress", vec![progress]),
            ("neither", vec![]),
        ];
        for (name, files) in cases {
            let answer = read(&shown(name, &files), "en");
            let sent = |file, value: Value| if files.contains(&file) { value } else { Value::Null };
            assert_eq!(answer["force"], sent(force, json!({ "fights": 9 })), "{name}");
            assert_eq!(answer["progress"], sent(progress, json!({ "readings": [] })), "{name}");
        }
    }

    #[test]
    fn the_combat_sheets_stay_in_rust() {
        let base = shown("sheets", &[
            ("kits.json", "\"KITS\""), ("gear.json", "\"GEAR\""), ("texts/en.json", "\"en\""),
        ]);
        let answer = payload(&base, "en", &[]).unwrap();
        assert!(!answer.contains("KITS") && !answer.contains("GEAR"), "{answer}");
    }

    #[test]
    fn english_stands_in_and_nothing_outside_the_manifest_is_read() {
        let base = shown("fallback", &[("texts/en.json", "\"en\"")]);
        fs::write(base.dir.join("secret.json"), "\"secret\"").unwrap();
        for lang in ["fr", "../secret"] {
            let answer = read(&base, lang);
            assert_eq!(answer["texts"], "en");
            assert_eq!(answer["champions"], Value::Null);
        }
    }
}
