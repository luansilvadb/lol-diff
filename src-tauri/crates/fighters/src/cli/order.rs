use fighters::{prepare, Person};

use super::{files, Done};

/// `order`: the ranks each champion is taken to have halfway and near the end, one line each.
pub fn order() -> Done {
    let sheets = files::sheets()?;
    let mut ids: Vec<&str> = sheets.champions().map(|champion| champion.id.as_str()).collect();
    ids.sort_unstable();
    for id in ids {
        let at = |level| {
            let person = Person { champion: id.to_string(), level, minute: 17.0, alone: true, ..Default::default() };
            prepare(&sheets, &person).map(|prepared| prepared.ranks())
        };
        println!("{id} {:?} {:?}", at(9).unwrap_or_default(), at(13).unwrap_or_default());
    }
    Ok(())
}
