//! Rune presets tuned for the matchup, summoner spells and skill orders.

use engine::loadout::{pick_spells, role_preset, skill_order, tune};
use engine::{BuildClass, Threats};

use crate::common::{calm, champ, db};

#[test]
fn a_jungle_tank_plays_aftershock() {
    let p = role_preset(BuildClass::Tank, Some("JUNGLE"), None);
    assert_eq!((p.keystone, p.rows.len()), ("Aftershock", 3));
}

#[test]
fn a_marksman_against_tanks_takes_cut_down_and_heavy_cc_brings_the_tenacity_shard() {
    let threats = Threats { tanks: 0.5, cc: 2.5, ..calm() };
    let tuned = tune(BuildClass::Marksman, Some("BOTTOM"), None, &threats, None);
    assert_eq!((tuned.p.rows[2], tuned.p.shards[2]), ("Cut Down", 5013));
    assert_eq!(tuned.reasons, ["loadout.cutDown", "loadout.tenacity"]);
}

#[test]
fn junglers_take_smite_bottom_laners_heal_or_cleanse() {
    let jungler = pick_spells(BuildClass::Bruiser, Some("JUNGLE"), None, &calm());
    assert_eq!(jungler.spells, ["SummonerFlash", "SummonerSmite"]);
    let controlled = Threats { cc: 3.0, ..calm() };
    assert_eq!(pick_spells(BuildClass::Marksman, Some("BOTTOM"), None, &controlled).spells[1], "SummonerBoost");
}

#[test]
fn a_known_max_order_is_used_and_the_table_has_18_levels() {
    let db = db();
    let s = skill_order(champ(&db, "Jinx"), BuildClass::Marksman, None);
    assert_eq!((s.max, s.known, s.levels.map(|l| l.len())), (vec!["Q".into(), "W".into(), "E".into()], true, Some(18)));
}
