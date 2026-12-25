//! The buy order and the next purchase towards it.

use engine::live::purchase_order;
use engine::{next_purchase, plan_item, Boots, Db, NextPurchase};

use crate::common::{db, id, name};

fn next(db: &Db, full: &[u32], boots: Option<&Boots>, owned: &[u32], gold: Option<f64>) -> Option<NextPurchase> {
    let owned: Vec<Option<f64>> = owned.iter().map(|&i| Some(f64::from(i))).collect();
    next_purchase(db, full, boots, &owned, gold, None).unwrap()
}

#[test]
fn buy_order_puts_boots_second_the_part_to_buy_fits_the_gold_and_uses_owned_parts() {
    let db = db();
    let cleaver = id(&db, "Black Cleaver");
    let phage = id(&db, "Phage");
    let greaves = boots(&db, "Berserker's Greaves");
    assert_eq!(purchase_order(&[cleaver, phage], Some(&greaves)), [cleaver, greaves.id, phage]);
    // Black Cleaver with Phage owned: Kindlegem + Pickaxe + combine cost remain.
    let plan = plan_item(&db, cleaver, &[Some(f64::from(phage))]).unwrap();
    assert_eq!(plan.cost, 3000.0 - 1100.0);
    let next = next(&db, &[cleaver], None, &[phage], Some(886.0)).unwrap();
    assert_eq!(next.id, cleaver);
    assert_eq!(name(&db, next.buy.unwrap().id), "Pickaxe");
    assert_eq!(next.parts.iter().map(|p| p.owned).collect::<Vec<_>>(), [true, false, false]);
    // Rune boots count as Boots: Steelcaps then costs 900.
    let steelcaps = plan_item(&db, id(&db, "Plated Steelcaps"), &[Some(2422.0)]).unwrap();
    assert_eq!(steelcaps.cost, 900.0);
}

fn boots(db: &Db, name: &str) -> Boots {
    Boots { id: id(db, name), upgrade: None, reason: None, reasons: Vec::new() }
}

#[test]
fn boots_already_bought_are_not_recommended_again_upgraded_ones_included() {
    let db = db();
    let cleaver = id(&db, "Black Cleaver");
    let wanted = boots(&db, "Berserker's Greaves");
    let of = |owned: &[u32]| next(&db, &[cleaver], Some(&wanted), owned, None);
    assert_eq!(of(&[cleaver]).unwrap().id, wanted.id);
    // Gunmetal Greaves is not tagged as boots by Riot.
    for name in ["Plated Steelcaps", "Armored Advance", "Gunmetal Greaves"] {
        assert_eq!(of(&[cleaver, id(&db, name)]), None, "{name}");
    }
}

#[test]
fn boots_are_not_recommended_as_a_seventh_item_nor_after_boots_the_shop_does_not_sell() {
    let db = db();
    let legendaries: Vec<u32> = db.items().iter().filter(|i| i.category == "legendary").take(6).map(|i| i.id).collect();
    let wanted = boots(&db, "Sorcerer's Shoes");
    let of = |kept: usize, more: u32| {
        let owned: Vec<u32> = legendaries[..kept].iter().copied().chain([more]).collect();
        next(&db, &legendaries[..5], Some(&wanted), &owned, None).map(|n| n.id)
    };
    // Six finished items and a trinket: no room for boots.
    assert_eq!(of(6, 3340), None);
    // Five items: the boots are next.
    assert_eq!(of(5, 3340), Some(wanted.id));
    // Six items with Boots among them: upgrading them uses that slot.
    assert_eq!(of(5, id(&db, "Boots")), Some(wanted.id));
    // Symbiotic Soles and Forever Forward are boots though the database lacks them.
    for unknown in [3010, 3176] {
        assert_eq!(of(5, unknown), None);
    }
}
