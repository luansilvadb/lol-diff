//! The answers recorded from the TypeScript engine this crate replaced, against this crate's, byte
//! for byte: the sample in tests/data shows any change of behaviour.

mod build_calls;
mod calls;
mod knowledge_calls;
mod run;
mod step_calls;

use std::path::Path;

#[test]
fn the_sample_matches_typescript() {
    let data = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/data");
    let report = run::compare(&data, &[data.join("sample.jsonl")]);
    report.assert_equal();
}

#[test]
#[ignore = "needs ENGINE_PARITY_DIR: a folder of recorded cases/ and dbs/ (git history has the recorder)"]
fn every_recorded_case_matches_typescript() {
    let Ok(dir) = std::env::var("ENGINE_PARITY_DIR") else { panic!("ENGINE_PARITY_DIR is not set") };
    let dir = Path::new(&dir);
    let mut files: Vec<_> = std::fs::read_dir(dir.join("cases"))
        .expect("the cases folder")
        .map(|entry| entry.expect("a case file").path())
        .collect();
    files.sort();
    let report = run::compare(&dir.join("dbs"), &files);
    report.print();
    report.assert_equal();
}
