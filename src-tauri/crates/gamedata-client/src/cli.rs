//! The command line of the binary.

use std::ffi::OsString;
use std::path::PathBuf;

pub const USAGE: &str = "The database of LoL Diff that ships with the installer.

gamedata-client --out <folder> [--url <base>]
gamedata-client --seal <folder>

  --out <folder>   downloads the current release into it; replaced only when the new database is
                   complete, and files it has are reused
  --url <base>     the published site (default: the production one)
  --seal <folder>  writes the manifest.json of a database built here, as release 0
  --help           show this text";

pub enum Args {
    Download { out: PathBuf, url: Option<String> },
    Seal { folder: PathBuf },
}

/// None when the help was asked for.
pub fn parse(mut args: impl Iterator<Item = OsString>) -> Result<Option<Args>, String> {
    let (mut out, mut url, mut seal) = (None, None, None);
    while let Some(arg) = args.next() {
        let name = arg.to_string_lossy();
        let slot = match name.as_ref() {
            "--out" => &mut out,
            "--url" => &mut url,
            "--seal" => &mut seal,
            "--help" | "-h" => return Ok(None),
            _ => return Err(format!("unknown argument {name} (see --help)")),
        };
        let value = args.next().filter(|value| !value.to_string_lossy().starts_with("--"));
        *slot = Some(value.ok_or_else(|| format!("{name} needs a value"))?);
    }
    let url = url.map(|url| url.into_string().map_err(|_| "--url is not text".to_string())).transpose()?;
    match (out, seal) {
        (Some(out), None) => Ok(Some(Args::Download { out: PathBuf::from(out), url })),
        (None, Some(folder)) if url.is_none() => Ok(Some(Args::Seal { folder: PathBuf::from(folder) })),
        _ => Err("either --out <folder> [--url <base>] or --seal <folder> (see --help)".into()),
    }
}
