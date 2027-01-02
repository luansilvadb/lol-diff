//! One run of the robot.

use std::panic::{catch_unwind, AssertUnwindSafe};
use std::path::PathBuf;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use engine::Db;
use gamedata::cdn::{content_listing, FileEntry, Manifest, META_FILE};
use gamedata::DbMeta;
use gamedata_builder::database::{build_database, Options, Report};
use gamedata_builder::model::{current_patch, Patch};
use gamedata_builder::source::Source;
use gamedata_builder::time::iso_millis;

use crate::site::{files_of, sha256};
use crate::{judge, Error, Result, Site, State};

/// Patch days and hiccups of the sources pass by themselves within hours.
const PATIENCE: Duration = Duration::from_secs(24 * 60 * 60);

pub struct Robot<'a> {
    pub site: Site,
    /// Scratch space.
    pub work: PathBuf,
    pub source: &'a dyn Source,
    /// Identifies the code: another one may write other files from the same sources.
    pub code: String,
    /// Builds again, and lets pass what is only very different from the published database.
    pub force: bool,
    pub now: SystemTime,
    pub progress: &'a (dyn Fn(&str) + Sync),
}

/// What a run did, a line for the log, and what the owner has to hear of.
#[derive(Debug, Default, PartialEq)]
pub struct Done {
    pub log: String,
    /// The release, when there is a new one.
    pub release: Option<u32>,
    /// Nothing goes out until somebody looks at this.
    pub problem: Option<String>,
    /// What entered the builds by itself.
    pub news: Vec<String>,
}

fn fingerprint(code: &str, patch: &Patch) -> String {
    let lists = patch.listings.iter().map(|(url, list)| format!("{url} {}", sha256(list)));
    sha256([code.to_string(), patch.version.clone()].into_iter().chain(lists).collect::<Vec<_>>().join("\n").as_bytes())
}

// A problem is told once, and again when another one or none was there in between.
fn troubled(state: &mut State, log: String, problem: String) -> Done {
    let is_new = state.problem.as_ref() != Some(&problem);
    state.problem = Some(problem.clone());
    Done { log, problem: is_new.then_some(problem), ..Done::default() }
}

impl Robot<'_> {
    fn seconds(&self) -> u64 {
        self.now.duration_since(UNIX_EPOCH).unwrap_or_default().as_secs()
    }

    fn down(&self, state: &mut State, why: String) -> Done {
        let since = *state.down_since.get_or_insert(self.seconds());
        let log = format!("the sources are not all there, will try again: {why}");
        if self.seconds() - since < PATIENCE.as_secs() {
            return Done { log, ..Done::default() };
        }
        troubled(state, log, "The sources have been down for a day.".into())
    }

    fn published(&self, release: &Manifest) -> Db {
        Db::read(|file| self.site.text(release, file))
    }

    fn is_published(&self, current: &Manifest, files: &[FileEntry], meta: &DbMeta) -> bool {
        let old = self.site.text(current, META_FILE).and_then(|text| serde_json::from_str::<DbMeta>(&text).ok());
        old.is_some_and(|old| content_listing(&current.files, &old) == content_listing(files, meta))
    }

    fn judged(&self, state: &mut State, built: Report) -> Result<Done> {
        let current = self.site.current()?;
        let published = current.as_ref().filter(|_| !self.force).map(|release| self.published(release));
        // A panic of the engine is the fault of what it was given, and the next run would have it too.
        let problems = catch_unwind(AssertUnwindSafe(|| judge(&self.work, published.as_ref())));
        let problems = problems.unwrap_or_else(|_| vec!["the engine panicked".into()]);
        if !problems.is_empty() {
            let problem = format!("The data of patch {} was not published.\n{}", built.meta.version, problems.join("\n"));
            return Ok(troubled(state, "the new data is not fit to go out".into(), problem));
        }
        state.problem = None;
        let files = files_of(&self.work)?;
        if current.is_some_and(|current| self.is_published(&current, &files, &built.meta)) {
            return Ok(Done { log: "the sources changed and the data did not".into(), ..Done::default() });
        }
        let release = self.site.publish(&built.meta.version, files, &self.work, iso_millis(self.now))?;
        let news = built.news.into_iter().filter(|line| state.news.insert(line.clone())).collect();
        let log = format!("published release {release}, patch {}", built.meta.version);
        Ok(Done { log, release: Some(release), news, ..Done::default() })
    }

    fn look(&self, state: &mut State) -> Result<Done> {
        use gamedata_builder::Error as Fault;
        let fingerprint = |patch: &Patch| fingerprint(&self.code, patch);
        let patch = match current_patch(self.source) {
            Err(error @ (Fault::Source { .. } | Fault::Client(_))) => return Ok(self.down(state, error.to_string())),
            patch => patch?,
        };
        if state.judged.as_ref() == Some(&fingerprint(&patch)) && !self.force {
            state.down_since = None;
            return Ok(Done { log: format!("nothing new, patch {}", patch.version), ..Done::default() });
        }
        if self.work.exists() {
            std::fs::remove_dir_all(&self.work).map_err(Error::io(&self.work))?;
        }
        let built = match build_database(self.source, &Options { out: &self.work, icons: true }, self.progress) {
            Err(error @ (Fault::Source { .. } | Fault::Client(_))) => return Ok(self.down(state, error.to_string())),
            Err(error @ Fault::Io { .. }) => return Err(error.into()),
            Err(error) => {
                state.judged = Some(fingerprint(&patch));
                let problem = format!("The data of patch {} does not read.\n{error}", patch.version);
                return Ok(troubled(state, "the sources changed shape".into(), problem));
            }
            Ok(built) => built,
        };
        if let Some(first) = built.failures.first() {
            return Ok(self.down(state, format!("{} icons, such as {first}", built.failures.len())));
        }
        state.down_since = None;
        built.warnings.iter().for_each(|warning| (self.progress)(&format!("warning: {warning}")));
        let done = self.judged(state, built)?;
        state.judged = Some(fingerprint(&patch));
        Ok(done)
    }
}

pub fn run(robot: &Robot) -> Result<Done> {
    let before = robot.site.state()?;
    let mut state = before.clone();
    let done = robot.look(&mut state)?;
    // Written only when it changed: an idle run leaves nothing to commit.
    if state != before {
        robot.site.remember(&state)?;
    }
    Ok(done)
}

/// Publishes again the release before the current one. The robot leaves it there until the sources
/// or its code change.
pub fn rollback(site: &Site, now: SystemTime) -> Result<Done> {
    let older = site.before()?.ok_or(Error::Refused("there is no earlier release to go back to"))?;
    let release = site.publish(&older.patch, older.files, std::path::Path::new(""), iso_millis(now))?;
    Ok(Done { log: format!("release {release} has the data of release {}", older.release), release: Some(release), ..Done::default() })
}
