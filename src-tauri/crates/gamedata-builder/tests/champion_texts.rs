//! What the database derives from the game's champion texts: the short biography, the tips, the
//! cost's name, the figures and the level-up rows.

mod common;

use gamedata_builder::model::LevelRow;
use gamedata_builder::text::{blurb, by_rank, champion_tips, cost_type, level_labels, tidy};
use serde_json::json;

use common::*;

#[test]
fn a_long_biography_is_cut_at_a_word_and_ends_in_dots() {
    let short = "a ".repeat(128);
    assert_eq!(blurb(&short), short.trim_end());
    // The comma before the cut goes with the space.
    let long = format!("{}end, {}", "word ".repeat(49), "tail ".repeat(9));
    assert_eq!(blurb(&long), format!("{}end...", "word ".repeat(49)));
}

#[test]
fn tips_come_from_the_newest_name_the_champion_has_one_per_list_entry() {
    let strings = table(json!({ "tips_ahri": "<li>Use <font color='#fff'>Charm</font>.</li><li> </li><li>Roam.</li>",
        "game_character_tips_ahri": "old", "character_ahri_opposingtips": "Dodge the Charm.",
        "{220f55c3aa}": "Reflect.", "{30dba4262e}": "Wait." }));
    let (ally, enemy) = champion_tips(&strings, "Ahri");
    assert_eq!((ally, enemy), (vec!["Use Charm.".to_string(), "Roam.".into()], vec!["Dodge the Charm.".to_string()]));
    // Mel's tips are listed by the hash of their names; no other champion reads those.
    assert_eq!(champion_tips(&strings, "Mel"), (vec!["Reflect.".to_string()], vec!["Wait.".to_string()]));
    assert_eq!(champion_tips(&strings, "Zed"), (vec![], vec![]));
}

#[test]
fn the_cost_keeps_what_follows_the_amount_the_database_holds() {
    let value = |name: &str| (name == "HPCost*100" || name == "HealthCost").then(|| "8".to_string());
    let cases = [
        ("@Cost@ Mana", "Mana"),
        // The database does not hold this figure, and the one in parentheses is the match's.
        ("Costs <font color='#C30'>@HPCost*100@% of current Health (@Tooltip@)</font>", "Costs 8% of current Health"),
        ("Costs @HealthCost@% of current Health (@f2@)", "Costs 8% of current Health"),
        // What the game gives no value for is not said.
        ("@Cost@ Mana and @Unknown@% Health", ""),
        ("No Cost", "No Cost"),
    ];
    for (cost, expected) in cases {
        assert_eq!(cost_type(cost, |name| name == "Cost", value), expected, "{cost}");
    }
}

#[test]
fn figures_show_one_value_per_rank_or_the_one_they_share() {
    assert_eq!(by_rank(&[12.0, 10.0, 8.0, 1.0], 3), "12/10/8");
    assert_eq!(by_rank(&[7.0, 7.0, 7.0, 1.0], 3), "7");
    // The f32 the game holds, and its "none".
    assert_eq!(by_rank(&[f64::from(0.1_f32), -1.0], 2), "0.1/0");
}

#[test]
fn level_up_rows_are_named_by_the_games_strings() {
    let row = |name: Option<&str>, kind: &str| LevelRow { name_override: name.map(String::from), kind: kind.into() };
    let strings = table(json!({ "spell_listtype_cost": "Cost", "spell_listtype_range": "Range",
        "spell_listtype_damage": "Damage", "own": "@spell.X@ {{ Spell_ListType_Damage }}" }));
    let rows = [row(None, "Cost"), row(None, "castRange"), row(Some("Own"), ""), row(None, "Haste")];
    let mut missing = Vec::new();
    assert_eq!(level_labels(&rows, &strings, &mut missing), ["Cost", "Range", "Damage"]);
    assert_eq!(missing, ["spell_listtype_haste"]);
}

#[test]
fn padding_goes_and_the_space_of_a_value_left_out_stays() {
    let html = "<attention> 25</attention><br>  Gain  <onhit>x</onhit> ( 5s) for  seconds  (0s) and  20.";
    assert_eq!(tidy(html), "<attention>25</attention><br>Gain <onhit>x</onhit> (5s) for  seconds (0s) and 20.");
}
