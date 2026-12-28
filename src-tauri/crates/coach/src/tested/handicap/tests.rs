use std::collections::{BTreeMap, BTreeSet};

use fighters::Sheets;
use gamedata::gear::{Gear, GearStat, ItemSheet};
use gamedata::{Champion, Kits};
use serde_json::json;

use crate::book::Book;
use crate::known::{Match, Seat};
use crate::tested::{Allowed, Tested, Tried, ALL};
use crate::typical::Typical;
use crate::Lane;

fn mage(id: &str) -> Option<Champion> {
    let said = json!({
        "id": id, "key": 1, "tags": [], "resource": "", "info": {}, "stats": {},
        "positions": [], "positionRates": null, "archetypes": [], "attackType": "RANGED",
        "damageType": "AP", "ratings": {}, "passiveIcon": "", "spells": [], "traits": {},
        "icon": "",
    });
    serde_json::from_value(said).ok()
}

fn giving(id: u32, stat: GearStat) -> ItemSheet {
    let mut sheet = ItemSheet {
        id,
        ..ItemSheet::default()
    };
    sheet.stats.insert(stat, 30.0);
    sheet
}

#[test]
fn the_planner_is_told_what_answers_the_enemies() {
    let mages = ["A", "B", "C", "D"];
    let champions: Vec<Champion> = mages.into_iter().filter_map(mage).collect();
    assert_eq!(champions.len(), mages.len());
    let gear = Gear {
        items: vec![
            giving(1, GearStat::MagicResist),
            giving(2, GearStat::Armor),
            giving(3, GearStat::MagicResist),
        ],
        ..Gear::default()
    };
    let sheets = Sheets::new(&champions, Kits::new(), gear);
    let lanes = BTreeMap::from([(ALL.to_string(), Tried::default())]);
    let typical = Typical {
        tested: Some(Tested {
            champions: BTreeMap::from([("Me".to_string(), lanes)]),
            ..Tested::default()
        }),
        ..Typical::default()
    };
    let book = Book::new(&sheets, &typical);
    let answers = |enemies: &[&str]| {
        let known = Match {
            enemies: enemies.iter().map(|who| Seat::at(who, Lane::Top)).collect(),
            ..Match::default()
        };
        let allowed = Allowed::to(&book, "Me", Lane::Top).holding(&known);
        allowed.handicap().answers
    };
    assert_eq!(answers(&mages), BTreeSet::from([1, 3]));
    assert_eq!(answers(&[]), BTreeSet::new());
}
