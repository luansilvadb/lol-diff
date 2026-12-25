//! Starting items and boots for a build class.

use gamedata::{Champion, Item};

use crate::{Boots, BuildClass, Db, Starter, Threats};

const MAGES: [BuildClass; 4] = [BuildClass::MageBurst, BuildClass::MageBattle, BuildClass::MageArtillery, BuildClass::Enchanter];

// The item of this name with the lowest id (game modes repeat the names).
fn by_name<'a>(db: &'a Db, name: &str) -> Option<&'a Item> {
    db.items().iter().filter(|i| i.name_en == name).min_by_key(|i| i.id)
}

fn main_starter<'a>(db: &'a Db, cls: BuildClass, role: Option<&str>, laner: Option<&Champion>) -> Option<&'a Item> {
    if role == Some("SUPPORT") {
        let support = |i: &&Item| i.category == "support";
        return db.items().iter().find(|i| support(i) && i.name_en == "World Atlas").or_else(|| db.items().iter().find(support));
    }
    if role == Some("JUNGLE") {
        return by_name(db, match cls {
            BuildClass::Tank => "Mosstomper Seedling",
            BuildClass::AssassinAd => "Gustwalker Hatchling",
            _ => "Scorchclaw Pup",
        });
    }
    let into_ranged = cls == BuildClass::Bruiser && laner.is_some_and(|l| l.attack_type == "RANGED");
    by_name(db, if MAGES.contains(&cls) || cls == BuildClass::ApBruiser {
        "Doran's Ring"
    } else if cls == BuildClass::Tank || into_ranged {
        "Doran's Shield"
    } else {
        "Doran's Blade"
    })
}

pub fn pick_starters(db: &Db, cls: BuildClass, role: Option<&str>, laner: Option<&Champion>) -> Vec<Starter> {
    let potion = by_name(db, "Health Potion");
    let main = main_starter(db, cls, role, laner);
    let potions = if main.is_some_and(|m| m.name_en == "Doran's Ring") { 2 } else { 1 };
    let main = main.map(|m| Starter { id: m.id, count: 1 });
    let potion = potion.map(|p| Starter { id: p.id, count: if role == Some("SUPPORT") { 2 } else { potions } });
    main.into_iter().chain(potion).collect()
}

// attacker: the champion's item style lives off attack speed, whatever its class.
fn boots_choice(cls: BuildClass, t: &Threats, attacker: bool) -> (&'static str, &'static str) {
    use BuildClass as C;
    if t.cc >= 2.0 || (t.ap >= 0.6 && cls != C::Marksman && !attacker) {
        ("Mercury's Treads", "build.bootsMercury")
    } else if t.ad >= 0.6 && (t.auto_attack >= 0.4 || t.burst_ad >= 0.2) {
        ("Plated Steelcaps", "build.bootsSteelcaps")
    } else if cls == C::Marksman || attacker {
        ("Berserker's Greaves", "build.bootsBerserker")
    } else if matches!(cls, C::MageBurst | C::MageBattle | C::MageArtillery) {
        ("Sorcerer's Shoes", "build.bootsSorcerer")
    } else if matches!(cls, C::Enchanter | C::AssassinAd) {
        ("Ionian Boots of Lucidity", "build.bootsLucidity")
    } else {
        (if t.ad >= t.ap { "Plated Steelcaps" } else { "Mercury's Treads" }, "build.bootsDefault")
    }
}

pub fn pick_boots(db: &Db, cls: BuildClass, t: &Threats, attacker: bool) -> Option<Boots> {
    let (name, reason) = boots_choice(cls, t, attacker);
    let boots = |i: &&Item| i.category == "boots";
    let found = db.items().iter().find(|i| i.name_en == name && boots(i)).or_else(|| db.items().iter().find(boots))?;
    let upgrade = found.into.first().copied().filter(|&id| id != 0);
    Some(Boots { id: found.id, upgrade, reason: Some(reason.to_string()), reasons: Vec::new() })
}
