use std::path::Path;
use std::sync::Barrier;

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
fn two_failures_at_once_are_told_apart() {
    // Dropped while its thread fails: nobody is caught before both have said what went wrong.
    struct Meet<'a>(&'a Barrier);
    impl Drop for Meet<'_> {
        fn drop(&mut self) {
            self.0.wait();
        }
    }
    let both = Barrier::new(2);
    let fail = |what: &'static str| {
        let work = || -> () {
            let _meet = Meet(&both);
            panic!("{what} went wrong")
        };
        caught(work).unwrap_err()
    };
    std::thread::scope(|scope| {
        let all = ["the draft", "the match"].map(|what| (what, scope.spawn(move || fail(what))));
        for (what, failed) in all {
            let error = failed.join().unwrap();
            assert!(error.contains("failures.rs") && error.contains(what), "{what}: {error}");
        }
    });
}

#[test]
fn failures_of_the_same_moment_are_as_many_files() {
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("target").join("test-failures").join("same");
    let _ = std::fs::remove_dir_all(&folder);
    let failures = Failures::new(folder.clone(), "1.2.3".into());
    (0..KEPT).for_each(|_| failures.keep((3, 1), "something", Situation::default()));
    assert_eq!(files::list(&folder).unwrap().len(), KEPT);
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
