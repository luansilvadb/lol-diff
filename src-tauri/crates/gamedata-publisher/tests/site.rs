//! What stays on the site, and the order it is written in.

mod common;

use gamedata_publisher::report::Outcome;

use common::*;

fn stored(robot: &Robot) -> Vec<String> {
    let files = std::fs::read_dir(robot.folder.join("site/v6/files")).unwrap();
    let mut names: Vec<String> = files.map(|file| file.unwrap().file_name().to_string_lossy().into_owned()).collect();
    names.sort();
    names
}

fn kept(robot: &Robot) -> Vec<String> {
    let releases = robot.site().releases().unwrap();
    let mut names: Vec<String> = releases
        .into_iter()
        .flat_map(|release| robot.manifest(release).files)
        .map(|file| gamedata::cdn::file_name(&file))
        .collect();
    names.sort();
    names.dedup();
    names
}

#[test]
fn ten_releases_are_kept_and_only_their_files() {
    let mut robot = Robot::new("cleanup");
    robot.check();
    let first = robot.stored(1, "items.json");
    let first_file = robot.manifest(1).files.into_iter().find(|file| file.path == "items.json").unwrap();
    // A file that is not the robot's is never touched.
    let other = robot.folder.join("site/v6/files/notes.txt");
    std::fs::write(&other, "mine").unwrap();
    for release in 2..=12u32 {
        robot.edit(|world| world.price(1001, 300 + release));
        robot.later(1);
        assert_eq!(robot.check(), Outcome::Published);
    }
    assert_eq!(robot.site().releases().unwrap(), (3..=12).collect::<Vec<_>>());
    assert!(!robot.site().blob(&first_file).exists(), "{first}");
    std::fs::remove_file(&other).unwrap();
    assert_eq!(stored(&robot), kept(&robot));
}

#[test]
fn a_held_build_keeps_its_files_until_it_is_replaced() {
    let mut robot = Robot::new("held-files");
    robot.check();
    robot.edit(|world| world.price(1001, 3000));
    assert_eq!(robot.check(), Outcome::Held);
    assert!(stored(&robot).len() > kept(&robot).len());
    robot.edit(|world| world.price(1001, 310));
    assert_eq!(robot.check(), Outcome::Published);
    assert_eq!(stored(&robot), kept(&robot));
}

#[test]
fn the_index_is_written_after_the_files_and_the_manifest() {
    let robot = Robot::new("order");
    // A folder in its place: writing the index fails, at whatever point it happens.
    std::fs::create_dir_all(robot.folder.join("site/v6/index.json/blocked")).unwrap();
    assert!(robot.try_check().is_err());
    let manifest = robot.manifest(1);
    assert!(manifest.files.iter().all(|file| robot.site().blob(file).is_file()));
}

#[test]
fn a_release_whose_manifest_fails_is_never_named_by_the_index() {
    let mut robot = Robot::new("order-manifest");
    robot.check();
    let before = robot.index();
    std::fs::create_dir_all(robot.folder.join("site/v6/manifests/2.json/blocked")).unwrap();
    robot.edit(|world| world.price(1001, 310));
    assert!(robot.try_check().is_err());
    assert_eq!(robot.index(), before);
    assert_eq!(robot.manifest(1).files.len(), robot.manifest(1).files.iter().filter(|f| robot.site().blob(f).is_file()).count());
}
