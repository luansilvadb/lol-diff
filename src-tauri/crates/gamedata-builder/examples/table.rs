//! Works the usual builds of a base out again, in its place: for when only the simulator or the
//! planner changed, and for timing. The base has to be there already, as `npm run fetch-data` leaves it.
//!
//! cargo run --release -p gamedata-builder --example table -- [folder] [threads]

use std::error::Error;
use std::path::{Path, PathBuf};
use std::time::Instant;

use gamedata_builder::{output, typical};

#[global_allocator]
static ALLOCATOR: mimalloc::MiMalloc = mimalloc::MiMalloc;

fn main() -> Result<(), Box<dyn Error>> {
    let mut args = std::env::args().skip(1);
    let own = || Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../resources/data");
    let base = args.next().map_or_else(own, PathBuf::from);
    let threads = args.next().and_then(|text| text.parse().ok()).unwrap_or_else(typical::threads);
    let read = |file: &str| std::fs::read(base.join(file));
    let (champions, kits, gear) = (read("champions.json")?, read("kits.json")?, read("gear.json")?);
    let tested = read("tested.json")?;
    let files = typical::Sources { champions: &champions, kits: &kits, gear: &gear, tested: &tested };
    let begun = Instant::now();
    let table = typical::make(&files, threads, &|step| println!("{:>5.0} s  {step}", begun.elapsed().as_secs_f64()))?;
    println!("{:>5.0} s  done with {threads} threads", begun.elapsed().as_secs_f64());
    Ok(output::write_file(&base.join("typical.json"), &table)?)
}
