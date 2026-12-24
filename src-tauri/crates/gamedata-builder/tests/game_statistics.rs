//! The statistics script: minified code that changes around the data that is read out of it.

mod common;

use common::*;

#[test]
fn the_statistics_are_found_whatever_stands_around_them() {
    let rates = r#"{"TOP":{},"JUNGLE":{},"MIDDLE":{"103":0.05},"BOTTOM":{},"SUPPORT":{},"NEW":{"103":1}}"#;
    let escaped = rates.replace('"', "\\\"");
    let scripts = [
        format!("x=JSON.parse('{rates}')"),
        format!("x=JSON.parse(\"{escaped}\")"),
        format!("x=JSON.parse(`{rates}`)"),
        // Other data parsed first, also some with positions that are not the whole set.
        format!("a=JSON.parse('[1]');b=JSON.parse('{{\"TOP\":{{}}}}');c=JSON.parse( '{rates}' );d=JSON.parse(e)"),
    ];
    for script in scripts {
        let mut source = complete();
        source.0.insert(statistics_url("15.9"), script.clone());
        let (champions, _) = built(&source, "game-script").unwrap();
        assert_eq!(champions[0]["positionRates"]["MIDDLE"], 5, "{script}");
    }
}

#[test]
fn a_statistics_script_without_the_five_positions_stops_the_build() {
    let with = |middle: &str| format!(r#"{{"TOP":{{}},"JUNGLE":{{}},"MIDDLE":{middle},"BOTTOM":{{}},"SUPPORT":{{}}}}"#);
    let cases = [
        ("<html>".to_string(), "no JSON.parse object"),
        ("JSON.parse('{\"SUPPORT\":{\"103\":0.1}".to_string(), "no JSON.parse object"),
        ("JSON.parse('{\"SUPPORT\":{},\"TOP\":{}}')".to_string(), "lack the positions JUNGLE, MIDDLE, BOTTOM"),
        (format!("JSON.parse('{}')", with(r#"{"103":null}"#)), "MIDDLE: invalid type: null"),
        (format!("JSON.parse('{}')", with(r#"{"103":"0.1"}"#)), "MIDDLE: invalid type: string"),
        // Already a percentage: 100 times what is read.
        (format!("JSON.parse('{}')", with(r#"{"103":5.4}"#)), "the rate of champion 103 is 5.4, not a fraction"),
        (format!("JSON.parse('{}')", with("[]")), "MIDDLE: invalid type: sequence"),
    ];
    for (script, expected) in cases {
        let mut source = complete();
        source.0.insert(statistics_url("15.9"), script);
        let error = built(&source, "game-broken-script").unwrap_err().to_string();
        let url = statistics_url("15.9");
        assert!(error.starts_with(&format!("unexpected data in {url}: ")) && error.contains(expected), "{error}");
    }
}
