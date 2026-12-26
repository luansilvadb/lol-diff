use std::path::Path;

use super::*;

#[test]
fn a_failure_says_what_went_wrong_and_where_even_on_another_thread() {
    let work = || {
        let ended = std::thread::scope(|scope| scope.spawn(|| panic!("seven")).join());
        ended.unwrap_or_else(|panic| std::panic::resume_unwind(panic))
    };
    let error = caught(work).unwrap_err();
    assert!(error.contains("failures.rs"), "{error}");
    assert_eq!(caught(|| 7), Ok(7));
}

#[test]
fn only_the_newest_are_kept_and_a_folder_that_cannot_be_written_is_no_failure() {
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("target").join("test-failures").join("many");
    let _ = std::fs::remove_dir_all(&folder);
    std::fs::create_dir_all(&folder).unwrap();
    for old in 0..KEPT {
        std::fs::write(folder.join(format!("10000000000{old:02}.json")), "{}").unwrap();
    }
    let failures = Failures::new(folder.clone(), "1.2.3".into());
    failures.keep((3, 1), "something", Situation::default());
    let mut left = files::list(&folder).unwrap();
    left.sort_unstable();
    assert_eq!((left.len(), left[0].as_str()), (KEPT, "1000000000001.json"));
    let file = folder.join(&left[KEPT - 1]);
    Failures::new(file, "1.2.3".into()).keep((3, 1), "something", Situation::default());
    Failures::default().keep((3, 1), "something", Situation::default());
}
