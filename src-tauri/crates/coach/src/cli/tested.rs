//! `coach tested`: what real players have tried with each champion, from how often they did.

use std::path::Path;

use advisor::{Catalog, Kind};
use coach::tested::{begun, count, ranked, usage, Begun, Counted, Kinds, Ranked, Tested, Together};

use super::load::{data, read, write};
use super::names::Names;

pub fn run([file, together, skills, outset]: [&str; 4], output: &str) -> Result<(), String> {
    let counted: Counted = read(Path::new(file))?;
    let together: Together = read(Path::new(together))?;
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
        ..count(&counted, &together, &of(Kind::Finished), &of(Kind::Boots))
    };
    let keystones = data.sheets.runes().filter(|rune| rune.row == 0);
    let kinds = Kinds {
        keystones: &keystones.map(|rune| rune.id).collect::<Vec<_>>(),
        boots: &of(Kind::Boots),
    };
    let table = Tested {
        usage: usage(&table, (&counted, &skills, &outset), kinds),
        ..table
    };
    write(Path::new(output), &table)?;
    let lists = table.champions.values().flat_map(|lanes| lanes.values());
    println!(
        "{} champions in {} lists, of {} players; {} pairs of items and boots do not go together",
        table.champions.len(),
        lists.clone().count(),
        table.players,
        lists.map(|tried| tried.apart.0.len()).sum::<usize>()
    );
    let choices = table.choices.values().flat_map(|lanes| lanes.values());
    println!(
        "{} lanes with choices counted: {} pairs with a keystone or an ability do not go together, {} items are only for a choice",
        choices.clone().count(),
        choices.clone().map(|one| one.apart.0.len()).sum::<usize>(),
        choices.flat_map(|one| one.own.values()).map(Vec::len).sum::<usize>()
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
