//! Champion records: positions, what the client's file says and what stands in for a champion a
//! source does not list.

mod common;

use gamedata::{Champion, DamageType, OrderedMap};
use gamedata_builder::assemble::{champion, ChampionSources};
use gamedata_builder::js::stringify;
use gamedata_builder::lanes::KeptChampion;
use gamedata_builder::model::SourceChampion;
use serde_json::{json, Value};

use common::*;

// As lanes.json keeps one: the type its builds deal, and its lanes.
fn kept(lanes: &[&str], damage: &str) -> KeptChampion {
    let start = json!({ "runes": [], "shards": [], "spells": [], "skills": "", "start": "", "boots": {}, "bootsAfter": 1,
        "first": {}, "later": {} });
    let lanes: serde_json::Map<String, Value> = lanes.iter().map(|lane| (lane.to_string(), start.clone())).collect();
    serde_json::from_value(json!({ "damage": damage, "lanes": lanes })).unwrap()
}

fn build(
    record: &SourceChampion,
    client: Value,
    kept: Option<&KeptChampion>,
    rates: Option<&OrderedMap<f64>>,
) -> Champion {
    let strings = table(json!({ "spell_listtype_cost": "Cost" }));
    let english = parsed_champion(client);
    let sources = ChampionSources { champion: record, english: &english, kept, rates, strings: &strings };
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
    let known = kept(&["BOTTOM", "TOP"], "AD");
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
fn the_damage_type_is_the_games_and_a_mixed_one_is_the_one_it_is_built_for() {
    let cases = [
        ("kMagic", Some("AD"), DamageType::Ap),
        ("kPhysical", Some("AP"), DamageType::Ad),
        ("kMixed", Some("AD"), DamageType::Ad),
        ("kSomethingNew", Some("AD"), DamageType::Ad),
        // Nobody counted it: the shop's scores (magic 8, attack 3).
        ("kMixed", None, DamageType::Ap),
    ];
    for (kind, counted, expected) in cases {
        let mut client = common::champion();
        client["tacticalInfo"]["damageType"] = json!(kind);
        let kept = counted.map(|damage| kept(&[], damage));
        let built = build(&source_champion(|_| {}), client, kept.as_ref(), None);
        assert_eq!(built.damage_type, expected, "{kind} {counted:?}");
    }
}

#[test]
fn a_champion_nobody_counted_gets_the_stand_ins() {
    let built = plain(|_| {});
    assert_eq!((built.attack_type.as_str(), built.positions.as_slice()), ("RANGED", &["MIDDLE".to_string()][..]));
    assert_eq!((built.tags.as_slice(), built.damage_type), (&["Mage".to_string(), "Assassin".to_string()][..], DamageType::Ap));
    let text = stringify(&built).unwrap();
    assert!(text.contains(r#""positionRates":null,"#), "{text}");
    // The order of the database's records.
    assert!(text.starts_with(r#"{"id":"Ahri","key":103,"tags":["Mage","Assassin"],"info":{"attack":3,"#), "{text}");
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
