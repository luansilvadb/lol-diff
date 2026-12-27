//! Healing for a share of what the same effect deals every so many attacks.

mod common;

use combat::{Aim, Effect, PacketEffect};
use common::{close, person, read_gear, read_kits};
use fighters::{prepare, LeftOut, Sheets, Why};
use gamedata::gear::ItemSheet;
use serde_json::{json, Value};

const TRIED: u32 = 999_503;

/// An item that deals 90 damage of a kind every third attack and heals by `healing`.
fn tried(kind: &str, healing: Value) -> ItemSheet {
    let hit = |kind: &str, formula: Value| {
        json!({"Hit": {"kind": kind, "formula": formula, "timing": "Instant", "when": "Always", "count": 1,
            "on_hit": false, "crit": false, "source": "tried"}})
    };
    let effects = [hit(kind, json!({"t": [{"c": [90]}]})), hit("Heal", healing)];
    let piece = json!({"name": "Tried", "trigger": {"NthAttack": {"every": 3}}, "on": "Target", "effects": effects});
    let sheet = json!({"id": TRIED, "name": "Tried", "category": "Legendary", "price": 3000, "combine": 1000,
        "from": [], "into": [], "limits": [], "stats": {}, "pieces": [piece]});
    serde_json::from_value(sheet).expect("a sheet")
}

/// What it heals with each attack, and what is said of it.
fn healed(kind: &str, healing: Value) -> (f64, Vec<LeftOut>) {
    let ((champions, kits), mut gear) = (read_kits(), read_gear());
    gear.items.push(tried(kind, healing));
    let sheets = Sheets::new(&champions, kits, gear);
    let who = prepare(&sheets, &person("Yasuo", 11)).expect("the champion has a sheet");
    let heals = |effects: &[Effect]| -> f64 {
        let packets = effects.iter().filter_map(|effect| match effect {
            Effect::Triggered { does, .. } => Some(&does.packets),
            _ => None,
        });
        let own = packets.flatten().filter(|packet| (packet.effect, packet.aim) == (PacketEffect::Heal, Aim::Caster));
        own.map(|packet| packet.amount.flat).sum()
    };
    let with = heals(&who.with(&[(TRIED, 0.0)]).effects) - heals(&who.with(&[]).effects);
    (with, who.item_left_out(TRIED))
}

#[test]
fn a_share_of_the_damage_is_healed_and_never_a_fifth_of_a_point() {
    let dealt = json!([{"Stat": {"stat": "DamageDealt", "scope": "Total"}}]);
    let (each, told) = healed("Magic", json!({"t": [{"c": [0.3], "x": dealt}]}));
    // 90 past the 50 magic resistance of an ordinary enemy is 60: 30% of it over three attacks.
    close(each, 60.0 * 0.3 / 3.0);
    assert!(told.iter().any(|left| left.why == Why::Guessed && (left.size - 18.0).abs() < 1e-6), "{told:?}");
}

#[test]
fn physical_damage_heals_by_what_gets_past_the_armor() {
    let dealt = json!([{"Stat": {"stat": "DamageDealt", "scope": "Total"}}]);
    let (each, _) = healed("Physical", json!({"t": [{"c": [0.3], "x": dealt}]}));
    // 90 past the 80 armor of an ordinary enemy is 50.
    close(each, 50.0 * 0.3 / 3.0);
}
