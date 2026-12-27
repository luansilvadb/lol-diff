//! The base is there before anybody asks for it.

use std::thread;
use std::time::{Duration, Instant};

use super::*;

/// A host that reads ahead what `data` shows, as the app does from the start.
fn reading(data: GameData) -> (Arc<EngineHost>, Arc<GameData>) {
    let (host, data) = (Arc::new(EngineHost::default()), Arc::new(data));
    let (reader, shown) = (host.clone(), data.clone());
    thread::spawn(move || reader.read_ahead(&shown));
    (host, data)
}

/// The revision of the base that was read, once it is this one.
fn read(host: &EngineHost, revision: u32) -> bool {
    let begun = Instant::now();
    let kept = || host.base.lock().unwrap().as_ref().map(|loaded| loaded.revision);
    while kept() != Some(revision) && begun.elapsed() < Duration::from_secs(20) {
        thread::sleep(Duration::from_millis(1));
    }
    kept() == Some(revision)
}

#[test]
fn a_base_is_read_with_nobody_asking_and_so_is_the_one_that_takes_its_place() {
    let first = base("ahead-first", &format!("[{CHAMPION}]"));
    let next = Shown { revision: 2, ..base("ahead-next", &format!("[{CHAMPION},{CHAMPION}]")) };
    let (host, data) = reading(showing(Some(first.clone())));
    for (shown, champions) in [(first, 1), (next, 2)] {
        data.replace(Published { shown: Some(shown.clone()), ..Published::default() });
        assert!(read(&host, shown.revision), "revision {} was not read", shown.revision);
        // Whoever asks now has no use for the files.
        fs::remove_dir_all(&shown.dir).unwrap();
        assert_eq!(ask(&host, &data).unwrap().answer, champions);
    }
}

#[test]
fn whoever_asks_during_the_reading_gets_the_same_one() {
    let data = showing(Some(base("ahead-once", &format!("[{CHAMPION}]"))));
    let host = Arc::new(EngineHost::default());
    // Nobody gets to read before all three are at it.
    let held = host.base.lock().unwrap();
    let (reader, data) = (host.clone(), Arc::new(data));
    let shown = data.clone();
    thread::spawn(move || reader.read_ahead(&shown));
    let asking = [0, 1].map(|_| {
        let (host, data) = (host.clone(), data.clone());
        thread::spawn(move || host.shown(&data).unwrap())
    });
    thread::sleep(Duration::from_millis(50));
    drop(held);
    // All of them are still held, so that no two readings could be at the same address.
    let [one, other] = asking.map(|asked| asked.join().unwrap());
    assert!(Arc::ptr_eq(&one, &other));
    assert!(Arc::ptr_eq(&one, &host.shown(&data).unwrap()));
}

#[test]
fn a_base_that_cannot_be_read_ahead_is_told_to_who_asks_and_the_next_one_is_still_read() {
    let broken = base("ahead-broken", "not json");
    let (host, data) = reading(showing(Some(broken)));
    assert!(matches!(ask(&host, &data), Err(Error::NoDatabase(_))));
    let good = Shown { revision: 2, ..base("ahead-good", &format!("[{CHAMPION}]")) };
    data.replace(Published { shown: Some(good), ..Published::default() });
    assert!(read(&host, 2));
}
