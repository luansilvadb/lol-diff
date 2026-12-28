//! A sound database (the first publication of the fake world) and the verdict on edits of it.

use std::path::PathBuf;

use gamedata_publisher::engine::EngineReport;
use gamedata_publisher::validate::{judge, read, Context, Database, Reasons, Verdict};

use super::Robot;

pub struct Sample {
    /// The database folder, with its icons.
    pub folder: PathBuf,
}

impl Sample {
    pub fn new(name: &str) -> Self {
        let robot = Robot::new(name);
        robot.check();
        let folder = robot.folder.join("laid");
        robot.site().lay_out(&robot.manifest(1).files, &folder).unwrap();
        Self { folder }
    }

    pub fn database(&self) -> Database {
        read(&self.folder, &mut Reasons::default()).unwrap()
    }

    /// Codes of the hard rules a candidate breaks.
    pub fn hard(&self, candidate: &Database) -> Vec<String> {
        codes(self.judge(candidate, None, &EngineReport::default()).hard)
    }

    /// Codes of the change rules a candidate breaks against the sound database.
    pub fn change(&self, candidate: &Database) -> Vec<String> {
        codes(self.judge(candidate, Some(&self.database()), &EngineReport::default()).change)
    }

    pub fn judge(&self, candidate: &Database, published: Option<&Database>, engine: &EngineReport) -> Verdict {
        let context =
            Context { folder: &self.folder, declared_items: Some(&[9000]), published, engine, same_reading: true };
        judge(candidate, &context)
    }

    /// The verdict when the code that read the published sheets is not the one that read these.
    pub fn judge_new_code(&self, candidate: &Database, published: &Database) -> Verdict {
        let (folder, engine) = (&self.folder, &EngineReport::default());
        let published = Some(published);
        let context = Context { folder, declared_items: Some(&[9000]), published, engine, same_reading: false };
        judge(candidate, &context)
    }

    /// The reasons for a folder that does not read.
    pub fn unread(&self, file: &str, edit: impl FnOnce(String) -> String) -> Vec<String> {
        let path = self.folder.join(file);
        let original = std::fs::read_to_string(&path).unwrap();
        std::fs::write(&path, edit(original.clone())).unwrap();
        let mut reasons = Reasons::default();
        assert!(read(&self.folder, &mut reasons).is_none(), "{file}");
        std::fs::write(&path, original).unwrap();
        codes(reasons.finish())
    }
}

fn codes(reasons: Vec<gamedata::cdn::HeldReason>) -> Vec<String> {
    reasons.into_iter().map(|reason| reason.code).collect()
}
