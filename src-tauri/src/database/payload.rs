//! The base on screen in one language as one JSON answer, put together from its files as they are
//! so that nothing is parsed and written again, with the boots that are finished ones (a rule of
//! the engine the windows follow the running match by).

use super::state::Shown;
use crate::error::Result;

const DATA: [&str; 5] = ["meta", "champions", "items", "runes", "summoners"];
/// Used when the base has no texts in the language asked for.
const FALLBACK_TEXTS: &str = "texts/en.json";

/// A file the manifest does not list is null.
fn file(shown: &Shown, path: &str) -> Result<String> {
    if !shown.files.iter().any(|listed| listed == path) {
        return Ok("null".to_string());
    }
    Ok(std::fs::read_to_string(shown.dir.join(path))?)
}

pub fn payload(shown: &Shown, lang: &str, finished_boots: &[u32]) -> Result<String> {
    let dir = serde_json::to_string(&shown.dir.to_string_lossy())?;
    let mut body = format!("{{\"release\":{},\"revision\":{},\"dir\":{dir}", shown.release, shown.revision);
    body += &format!(",\"finishedBoots\":{}", serde_json::to_string(finished_boots)?);
    for name in DATA {
        body += &format!(",\"{name}\":{}", file(shown, &format!("{name}.json"))?);
    }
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
    fn what_only_the_engine_reads_stays_in_rust() {
        let base = shown("engine", &[("lanes.json", "\"LANES\""), ("matchups.json", "\"MATCHUPS\""), ("texts/en.json", "\"en\"")]);
        let answer = payload(&base, "en", &[]).unwrap();
        assert!(!answer.contains("LANES") && !answer.contains("MATCHUPS"), "{answer}");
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
