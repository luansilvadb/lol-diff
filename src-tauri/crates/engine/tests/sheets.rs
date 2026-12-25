//! What recommendations of items need beside the rest of the database.

use std::collections::HashMap;

use engine::Db;

fn read(files: &[(&str, &str)]) -> Db {
    let files: HashMap<&str, &str> = files.iter().copied().collect();
    Db::read(|file| files.get(file).map(ToString::to_string))
}

const GEAR: &str = r#"{"patch":"16.24","items":[],"runes":[],"shards":[],"spells":[]}"#;
const TYPICAL: &str = r#"{"patch":"16.24","cast":{},"builds":{},"ranks":{}}"#;

#[test]
fn the_sheets_and_the_usual_builds_are_there_together_or_not_at_all() {
    let whole = [("kits.json", "{}"), ("gear.json", GEAR), ("typical.json", TYPICAL)];
    assert_eq!(read(&whole).book().map(|book| book.typical.patch.as_str()), Some("16.24"));
    for lost in 0..whole.len() {
        let mut files = whole;
        files[lost].1 = "[1";
        assert!(read(&files).book().is_none(), "{} broken", files[lost].0);
        let db = read(&[&whole[..lost], &whole[lost + 1..]].concat());
        assert!(db.book().is_none() && db.champions().is_empty(), "{} missing", whole[lost].0);
    }
}
