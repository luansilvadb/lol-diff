//! `coach tested`: what real players have tried with each champion, from how often they did.

use std::path::Path;

use advisor::{Catalog, Kind};
use coach::tested::{begun, count, ranked, Begun, Counted, Pairs, Ranked, Tested};

use super::load::{data, read, write};
use super::names::Names;

pub fn run([file, pairs, skills, outset]: [&str; 4], output: &str) -> Result<(), String> {
    let counted: Counted = read(Path::new(file))?;
    let pairs: Pairs = read(Path::new(pairs))?;
    let skills: Ranked = read(Path::new(skills))?;
    let outset: Begun = read(Path::new(outset))?;
    let data = data()?;
    let sheets: Vec<_> = data.sheets.items().cloned().collect();
    let catalog = Catalog::new(&sheets);
    let of = |kind: Kind| -> Vec<u32> {
        let items = catalog.iter().filter(|item| item.kind == kind);
        items.map(|item| item.id).collect()
    };
    let table = Tested {
        skills: ranked(&skills),
        outset: begun(&outset, &[of(Kind::Starter), of(Kind::Jungle)].concat()),
        ..count(&counted, &pairs, &of(Kind::Finished), &of(Kind::Boots))
    };
    write(Path::new(output), &table)?;
    let lists = table.champions.values().flat_map(|lanes| lanes.values());
    println!(
        "{} champions in {} lists, of {} players; {} pairs of items do not go together",
        table.champions.len(),
        lists.clone().count(),
        table.players,
        lists.map(|tried| tried.apart.0.len()).sum::<usize>()
    );
    let keys = table.skills.values().flat_map(|lanes| lanes.values());
    println!(
        "{} lists of abilities: {} orders to finish two of them, {} starts",
        keys.clone().count(),
        keys.clone().map(|keys| keys.pairs.len()).sum::<usize>(),
        keys.map(|keys| keys.starts.len()).sum::<usize>()
    );
    let outset = table.outset.values().flat_map(|lanes| lanes.values());
    println!(
        "{} lists of how a match begins: {} items, {} sets of three shards",
        outset.clone().count(),
        outset.clone().map(|one| one.items.len()).sum::<usize>(),
        outset.map(|one| one.shards.len()).sum::<usize>()
    );
    println!("new items: {}", Names::new(&data.sheets)?.list(&table.new));
    Ok(())
}
