//! `gamedata-client`: wiring of the command line to the library.

mod cli;

use std::process::ExitCode;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::Instant;

use gamedata_client::{prepare, seal, Fetch, HttpFetch, Result, DEFAULT_URL};

/// Says at the end how much was fetched (sizes after gzip is undone).
struct Counting {
    site: HttpFetch,
    requests: AtomicU64,
    bytes: AtomicU64,
}

impl Fetch for Counting {
    fn fetch(&self, path: &str, limit: u64) -> Result<Vec<u8>> {
        let body = self.site.fetch(path, limit)?;
        self.requests.fetch_add(1, Ordering::Relaxed);
        self.bytes.fetch_add(body.len() as u64, Ordering::Relaxed);
        Ok(body)
    }
}

fn run() -> std::result::Result<(), String> {
    let Some(args) = cli::parse(std::env::args_os().skip(1))? else {
        println!("{}", cli::USAGE);
        return Ok(());
    };
    let (out, url) = match args {
        cli::Args::Download { out, url } => (out, url),
        cli::Args::Seal { folder } => {
            let manifest = seal(&folder).map_err(|error| error.to_string())?;
            println!("Sealed as release {}: patch {}, {} files.", manifest.release, manifest.patch, manifest.files.len());
            return Ok(());
        }
    };
    let site = HttpFetch::new(url.as_deref().unwrap_or(DEFAULT_URL)).map_err(|error| error.to_string())?;
    let site = Counting { site, requests: AtomicU64::new(0), bytes: AtomicU64::new(0) };
    let started = Instant::now();
    let manifest = prepare(&site, &out).map_err(|error| error.to_string())?;
    let size: u64 = manifest.files.iter().map(|file| file.size).sum();
    let (release, patch, files) = (manifest.release, &manifest.patch, manifest.files.len());
    let (requests, bytes) = (site.requests.into_inner(), site.bytes.into_inner());
    println!("Database ready: release {release}, patch {patch}, {files} files, {size} bytes.");
    println!("Downloaded {bytes} bytes in {requests} requests, {:.1} s.", started.elapsed().as_secs_f64());
    Ok(())
}

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("error: {error}");
            ExitCode::FAILURE
        }
    }
}
