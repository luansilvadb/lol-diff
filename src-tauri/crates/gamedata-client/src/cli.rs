//! The command line of the binary.

use std::ffi::OsString;
use std::path::PathBuf;

pub const USAGE: &str = "Downloads the current database of LoL Diff into a folder, for the installer.

gamedata-client --out <folder> [--url <base>]

  --out <folder>   replaced only when the new database is complete; files it has are reused
  --url <base>     the published site (default: the production one)
  --help           show this text";

pub struct Args {
    pub out: PathBuf,
    pub url: Option<String>,
}

/// None when the help was asked for.
pub fn parse(mut args: impl Iterator<Item = OsString>) -> Result<Option<Args>, String> {
    let (mut out, mut url) = (None, None);
    while let Some(arg) = args.next() {
        let name = arg.to_string_lossy();
        let slot = match name.as_ref() {
            "--out" => &mut out,
            "--url" => &mut url,
            "--help" | "-h" => return Ok(None),
            _ => return Err(format!("unknown argument {name} (see --help)")),
        };
        let value = args.next().filter(|value| !value.to_string_lossy().starts_with("--"));
        *slot = Some(value.ok_or_else(|| format!("{name} needs a value"))?);
    }
    let out = PathBuf::from(out.ok_or("--out <folder> is required (see --help)")?);
    let url = url.map(|url| url.into_string().map_err(|_| "--url is not text".to_string()));
    Ok(Some(Args { out, url: url.transpose()? }))
}
