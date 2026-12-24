//! The check with the real recommendation engine, which is still TypeScript: a script that gets a
//! database folder (and the published one) and answers in JSON.

use std::path::{Path, PathBuf};
use std::process::Command;

use serde::Deserialize;

use crate::{Error, Result};

#[derive(Clone, Debug, Default, Deserialize)]
pub struct EngineFailure {
    pub champion: Option<String>,
    pub role: Option<String>,
    pub enemy: Option<String>,
    pub reason: String,
}

#[derive(Clone, Debug, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct EngineReport {
    /// Builds and counter lists computed.
    pub total: u32,
    pub failures: Vec<EngineFailure>,
    /// Main builds that could be compared with the published database.
    pub compared: u32,
    /// Share of them that stayed the same, in %; None when nothing was compared.
    pub same_percent: Option<f64>,
    /// Champions with a main build that changed.
    pub changed: Vec<String>,
}

pub trait Engine {
    fn check(&self, candidate: &Path, published: Option<&Path>) -> Result<EngineReport>;
}

pub struct NodeEngine {
    pub node: PathBuf,
    pub script: Option<PathBuf>,
}

impl Engine for NodeEngine {
    fn check(&self, candidate: &Path, published: Option<&Path>) -> Result<EngineReport> {
        let script = self.script.as_ref().ok_or_else(|| Error::Usage("--engine <script> is required".into()))?;
        let mut command = Command::new(&self.node);
        command.arg("--experimental-strip-types").arg(script).arg(candidate).args(published);
        let output = command.output().map_err(|e| Error::Engine(format!("could not start {}: {e}", self.node.display())))?;
        if !output.status.success() {
            let said = String::from_utf8_lossy(&output.stderr);
            return Err(Error::Engine(format!("{} ({})", said.trim(), output.status)));
        }
        serde_json::from_slice(&output.stdout).map_err(|e| Error::Engine(format!("unreadable answer: {e}")))
    }
}
