pub mod ask;
mod duel;
mod files;
mod left;
mod order;
mod sweep;

use std::error::Error;

pub use duel::duel;
pub use left::left_out;
pub use order::order;
pub use sweep::sweep;

pub type Done = Result<(), Box<dyn Error>>;

/// `show <champion> <level> [items...]`
pub fn show(words: &[&str]) -> Done {
    let sheets = files::sheets()?;
    let asked = ask::Asked::read(&sheets, words)?;
    let prepared = asked.prepared(&sheets)?;
    let (fighter, origins) = prepared.explained(&asked.items);
    println!("{}", fighters::describe(&fighter));
    println!("\nabilities from: {}", origins.abilities.join(", "));
    println!("effects from: {}", origins.effects.join(", "));
    let left: Vec<_> = prepared
        .left_out()
        .iter()
        .cloned()
        .chain(asked.items.iter().flat_map(|(id, _)| prepared.item_left_out(*id)))
        .chain(origins.dropped)
        .collect();
    if !left.is_empty() {
        println!("\nleft out or guessed:");
        left.iter().for_each(|left| println!("  {left}"));
    }
    Ok(())
}
