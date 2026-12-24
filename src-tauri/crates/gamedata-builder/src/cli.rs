//! The command line.

use std::ffi::OsString;
use std::path::PathBuf;

use gamedata_builder::{Error, Result};

pub const USAGE: &str = "Builds the champion and item database of LoL Diff.

gamedata-builder --out <folder> [options]

  --out <folder>       where the database is written
  --inputs <folder>    read recorded answers from this folder instead of the network
  --record <folder>    keep a copy of every answer read, for --inputs
  --icon-list <file>   write the list of icons (URL and file) as JSON
  --no-icons           do not download the icons
  --help               show this text";

pub struct Args {
    pub out: PathBuf,
    pub inputs: Option<PathBuf>,
    pub record: Option<PathBuf>,
    pub icon_list: Option<PathBuf>,
    pub icons: bool,
}

/// None when the help was asked for.
pub fn parse(mut args: impl Iterator<Item = OsString>) -> Result<Option<Args>> {
    let (mut out, mut inputs, mut record, mut icon_list, mut icons) = (None, None, None, None, true);
    while let Some(arg) = args.next() {
        let name = arg.to_string_lossy();
        let slot = match name.as_ref() {
            "--out" => &mut out,
            "--inputs" => &mut inputs,
            "--record" => &mut record,
            "--icon-list" => &mut icon_list,
            "--no-icons" => {
                icons = false;
                continue;
            }
            "--help" | "-h" => return Ok(None),
            _ => return Err(Error::Usage(format!("unknown argument {name} (see --help)"))),
        };
        let value = args.next().filter(|value| !value.to_string_lossy().starts_with("--"));
        *slot = Some(PathBuf::from(value.ok_or_else(|| Error::Usage(format!("{name} needs a value")))?));
    }
    let out = out.ok_or_else(|| Error::Usage("--out <folder> is required (see --help)".into()))?;
    Ok(Some(Args { out, inputs, record, icon_list, icons }))
}
