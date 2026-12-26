//! The TypeScript types of the screens' requests and answers, written from the structs of this
//! crate. The test fails when the file in the app is out of date;
//! `UPDATE_TYPES=1 cargo test -p engine` writes it again.

use std::path::Path;

use ts_rs::{Config, TS};

use super::*;
use crate::counters::Matchups;
use crate::live::NextSkill;
use crate::plan::{ItemQuestion, ItemSeat, LastPlan, SeenItem};
use crate::roles::RolePick;
use crate::runes::{EnemyKeystone, KeystoneTip, RuneGuide};
use crate::team::{AllyTip, Brief, Composition, Compositions, Pick, TeamNotes, TeamQuery};
use crate::*;

const FILE: &str = "../../../src/core/recommendation/generatedTypes.ts";

const HEADER: &str = "\
// Generated from the engine crate (src-tauri/crates/engine): do not edit.
// `UPDATE_TYPES=1 cargo test -p engine` writes it again.

import type { Role } from '../data/types.ts';
import type { LearningEntry } from '../history/types.ts';
import type { HiddenBoots, Scores } from '../live/types.ts';
import type { TextKey } from '../shared/json.ts';
";

fn declarations() -> Vec<String> {
    let cfg = Config::default();
    macro_rules! declare {
        ($($type:ty),*) => { vec![$(export(<$type>::docs(), &<$type>::decl(&cfg))),*] };
    }
    declare![
        // Answers of the engine.
        BuildClass, ItemStyle, Reason, CounterPick, RecommendedRunes, SkillOrder, Spells, Starter, Boots,
        BuildItem, Purchase, Part, NextPurchase, Build, Matchups, NextSkill, Brief, AllyTip, Composition, Compositions,
        TeamNotes, KeystoneTip, EnemyKeystone, RuneGuide,
        // What the screens ask and are answered.
        Answered<()>, SeenItem, ItemSeat, LastPlan, ItemQuestion, Progress, Asker, Worked,
        Pick, TeamQuery, ClientPage, HistoryRequest, Kit, KitAnswer, DraftSeat, DraftRequest, DraftBoard,
        DraftFocusRequest, DraftFocus, ChampionRequest, ChampionAnswer, MatchMe, MatchAlly, MatchEnemy, MatchRequest,
        ItemOption, AdviceState, Advice, StepState, StepPart, BuyStep, MatchAnswer, LoadingRequest, LoadingAnswer,
        RolePick, RolesRequest, RolesAnswer, WhyRequest, FactorKind, WhyFactor, WhyPart, WhySecond, WhyCard
    ]
}

fn export(docs: Option<String>, declaration: &str) -> String {
    let lines = declaration.replace("*/ ", "*/\n  ").replace(", /*", ",\n  /*");
    format!("{}export {lines}\n", docs.unwrap_or_default())
}

#[test]
fn the_types_in_the_app_are_those_of_this_crate() {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join(FILE);
    let wanted = format!("{HEADER}\n{}", declarations().join("\n"));
    if std::env::var_os("UPDATE_TYPES").is_some() {
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(&path, &wanted).unwrap();
    }
    let found = std::fs::read_to_string(&path).unwrap_or_default().replace("\r\n", "\n");
    assert!(found == wanted, "{} is out of date: run UPDATE_TYPES=1 cargo test -p engine", path.display());
}
