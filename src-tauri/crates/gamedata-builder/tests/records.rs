//! Items, runes, summoner spells and texts as records, from the files as they are loaded.

mod common;

use std::collections::HashMap;

use gamedata_builder::assemble::{items, runes, summoners, texts_of, Language};
use gamedata_builder::model::{load, ClientFiles, Inputs, StringTable};
use serde_json::json;

use common::*;

fn inputs() -> Inputs {
    load(&network(), "15.9").unwrap()
}

fn strings<'a>(inputs: &'a Inputs, lang: &str) -> &'a StringTable {
    &inputs.items.strings.iter().find(|(found, _)| *found == lang).unwrap().1
}

#[test]
fn items_runes_and_summoner_spells_keep_what_the_app_uses() {
    let inputs = inputs();
    let shop = items(&inputs.english.items, &inputs.rift.items, &inputs.items, &mut Vec::new()).unwrap();
    let boots = &shop.items[0];
    assert_eq!((shop.items.len(), boots.id, boots.category.as_str(), &boots.into), (1, 1001, "component", &vec![3006]));
    assert_eq!((boots.name_en.as_str(), boots.icon.as_str()), ("Boots", "img/item/1001.png"));
    let runes = runes(&inputs.english.styles, &inputs.english.perks, &inputs.perks).unwrap();
    let tree = &runes.trees[0];
    assert_eq!(
        (tree.id, tree.key.as_str(), tree.name_en.as_str(), tree.slots.len()),
        (8100, "Domination", "Domination", 1)
    );
    assert_eq!((tree.slots[0][0].key.as_str(), runes.shards.len(), runes.shards[0].id), ("Electrocute", 1, 5008));
    let flash = &summoners(&inputs.english.summoners, &inputs.rift.spells, strings(&inputs, "en")).unwrap()[0];
    assert_eq!((flash.id, flash.key.as_str(), flash.name_en.as_str()), (4, "SummonerFlash", "Flash"));
    assert_eq!((flash.cooldown.as_str(), flash.icon.as_str()), ("300", "img/summoner/SummonerFlash.png"));
}

#[test]
fn a_spell_the_game_cannot_name_is_an_error() {
    let inputs = inputs();
    let unnamed = table(json!({}));
    let error = summoners(&inputs.english.summoners, &inputs.rift.spells, &unnamed).unwrap_err().to_string();
    assert_eq!(error, "unexpected data: the game has no summoner spell named Flash");
}

#[test]
fn texts_carry_each_language_and_fall_back_to_english() {
    let inputs = inputs();
    let passive = "<passive>Speed</passive><br>Faster.";
    let files = game_items(&[(1001, json!({}), passive)]);
    let shop = items(&inputs.english.items, &inputs.rift.items, &files, &mut Vec::new()).unwrap();
    let (files, champions) = (&inputs.english, &inputs.champions.english);
    let english = Language { lang: "en", files, champions, strings: strings(&inputs, "en") };
    let nothing =
        ClientFiles { items: HashMap::new(), perks: HashMap::new(), styles: Vec::new(), summoners: Vec::new() };
    let no_champions = HashMap::new();
    let strings = strings(&inputs, "pt-BR");
    let bare = Language { lang: "pt-BR", files: &nothing, champions: &no_champions, strings };
    let texts = texts_of(&bare, &english, &inputs.champions.all, &shop.items, shop.effects.get("pt-BR")).unwrap();
    assert_eq!(texts.champions["Ahri"].title, "the Nine-Tailed Fox");
    assert_eq!(texts.items[&1001].effects.as_ref().unwrap()[0].text, "Faster.");
    assert_eq!((texts.items[&1001].name.as_str(), texts.items[&1001].plaintext.as_str()), ("Boots", "Slightly faster"));
    assert_eq!(
        texts.items[&1001].description,
        "<maintext><stats><attention>25</attention> Move Speed</stats></maintext>"
    );
    let full = texts_of(&english, &english, &inputs.champions.all, &shop.items, None).unwrap();
    assert_eq!(full.summoners["4"].name, "Flash");
    assert_eq!(
        (full.runes[&8100].name.as_str(), full.runes[&8112].description.as_deref()),
        ("Domination", Some("Burst."))
    );
    assert!(!full.runes.contains_key(&5008), "a shard has no text of its own");
}
