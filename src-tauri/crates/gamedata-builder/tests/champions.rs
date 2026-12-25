//! Champion records: positions, what the client's file says and what stands in for a champion a
//! source does not list.

mod common;

use gamedata::{Champion, DamageType, OrderedMap};
use gamedata_builder::assemble::{champion, ChampionSources};
use gamedata_builder::js::stringify;
use gamedata_builder::model::{MerakiChampion, SourceChampion};
use serde_json::{json, Value};

use common::*;

fn meraki(positions: &[&str], adaptive: &str) -> MerakiChampion {
    serde_json::from_value(json!({ "resource": "MANA", "roles": ["BURST"], "adaptiveType": adaptive,
        "positions": positions }))
    .unwrap()
}

fn build(
    record: &SourceChampion,
    client: Value,
    meraki: Option<&MerakiChampion>,
    rates: Option<&OrderedMap<f64>>,
) -> Champion {
    let strings = table(json!({ "spell_listtype_cost": "Cost" }));
    let english = parsed_champion(client);
    let sources = ChampionSources { champion: record, english: &english, meraki, rates, strings: &strings };
    champion(&sources, &mut Vec::new()).unwrap()
}

fn plain(edit: impl FnOnce(&mut Value)) -> Champion {
    let mut client = common::champion();
    edit(&mut client);
    build(&source_champion(|_| {}), client, None, None)
}

#[test]
fn positions_are_ordered_by_pick_rate() {
    let rates: OrderedMap<f64> =
        [("TOP", 0.004), ("JUNGLE", 2.675), ("MIDDLE", 7.0), ("BOTTOM", 0.0), ("SUPPORT", 7.0)]
            .map(|(position, rate)| (position.to_string(), rate))
            .into_iter()
            .collect();
    let known = meraki(&["BOTTOM", "TOP"], "PHYSICAL_DAMAGE");
    let built = build(&source_champion(|_| {}), common::champion(), Some(&known), Some(&rates));
    // Equal rates keep their order; a rate that rounds to 0 does not add its position.
    assert_eq!(built.positions, ["MIDDLE", "SUPPORT", "JUNGLE", "BOTTOM", "TOP"]);
    let shares = stringify(&built.position_rates).unwrap();
    assert_eq!(shares, r#"{"TOP":0,"JUNGLE":2.68,"MIDDLE":7,"BOTTOM":0,"SUPPORT":7}"#);
}

#[test]
fn the_games_scores_are_the_ratings_and_zero_is_one_of_them() {
    let ratings = |built: &Champion| stringify(&built.ratings).unwrap();
    let built = plain(|_| {});
    assert_eq!(ratings(&built), r#"{"damage":3,"toughness":1,"control":2,"mobility":3,"utility":1,"difficulty":2}"#);
    let zeros = plain(|file| {
        file["playstyleInfo"] = json!({ "damage": 0, "durability": 0, "crowdControl": 0, "mobility": 0, "utility": 0 });
        file["tacticalInfo"]["difficulty"] = json!(0);
    });
    assert_eq!(ratings(&zeros), r#"{"damage":0,"toughness":0,"control":0,"mobility":0,"utility":0,"difficulty":0}"#);
}

#[test]
fn the_damage_type_is_the_games_and_a_mixed_one_follows_the_adaptive_force() {
    let cases = [
        ("kMagic", "PHYSICAL_DAMAGE", DamageType::Ap),
        ("kPhysical", "MAGIC_DAMAGE", DamageType::Ad),
        ("kMixed", "PHYSICAL_DAMAGE", DamageType::Ad),
        ("kMixed", "MAGIC_DAMAGE", DamageType::Ap),
        ("kSomethingNew", "PHYSICAL_DAMAGE", DamageType::Ad),
        // No adaptive force to follow: the shop's scores (magic 8, attack 3).
        ("kMixed", "", DamageType::Ap),
    ];
    for (kind, adaptive, expected) in cases {
        let mut client = common::champion();
        client["tacticalInfo"]["damageType"] = json!(kind);
        let built = build(&source_champion(|_| {}), client, Some(&meraki(&[], adaptive)), None);
        assert_eq!(built.damage_type, expected, "{kind} {adaptive}");
    }
}

#[test]
fn a_champion_the_other_sources_do_not_list_gets_the_stand_ins() {
    let built = plain(|_| {});
    assert_eq!((built.resource.as_str(), built.attack_type.as_str()), ("MANA", "RANGED"));
    assert_eq!(built.positions, ["MIDDLE"]);
    assert_eq!(built.tags, ["Mage", "Assassin"]);
    assert_eq!(built.archetypes, ["MAGE", "ASSASSIN"]);
    assert_eq!(built.damage_type, DamageType::Ap);
    assert_eq!(built.scaling, None);
    let text = stringify(&built).unwrap();
    assert!(text.contains(r#""positionRates":null,"#) && !text.contains("scaling"), "{text}");
    // The order of the database's records.
    assert!(
        text.starts_with(r#"{"id":"Ahri","key":103,"tags":["Mage","Assassin"],"resource":"MANA","info":{"attack":3,"#)
    );
    let melee = plain(|file| file["tacticalInfo"]["attackType"] = json!("melee"));
    assert_eq!(melee.attack_type, "MELEE");
}

#[test]
fn spells_carry_one_figure_per_rank_and_their_icons_and_rows() {
    let built = plain(|file| {
        file["spells"][0]["cooldownCoefficients"] = json!([12, 10, 8, 6, 4, 4, 4]);
        file["spells"][1]["costCoefficients"] = json!([0.25, 0.25, 0.25, 0.25, 0.25, 9, 9]);
        file["spells"][2]["range"] = json!([-1, -1, -1, -1, -1, -1, -1]);
    });
    let [q, w, e, r] = &built.spells[..] else { panic!("four spells") };
    assert_eq!(
        (q.key.as_str(), q.cooldown.as_str(), q.cost.as_str(), q.range.as_str()),
        ("Q", "12/10/8/6/4", "60", "900")
    );
    assert_eq!((w.cost.as_str(), e.range.as_str(), r.maxrank), ("0.25", "0", 3));
    assert_eq!((q.icon.as_str(), &q.labels), ("img/spell/AhriQ.png", &vec!["Cost".to_string()]));
    // The record names the picture in lower case; the client keeps its capitals.
    assert_eq!(built.passive_icon, "img/passive/Ahri_SoulEater2.png");
}

#[test]
fn the_stats_are_the_records_and_regeneration_is_counted_per_five_seconds() {
    let built = plain(|_| {});
    let stat = |name: &str| built.stats[name];
    assert_eq!([stat("hp"), stat("mp"), stat("attackdamageperlevel"), stat("crit")], [590.0, 418.0, 3.0, 0.0]);
    assert_eq!(
        [stat("hpregen"), stat("hpregenperlevel"), stat("mpregen"), stat("attackspeed")],
        [2.5, 0.6, 8.0, 0.668]
    );
}
