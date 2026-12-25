//! A build for a screen: with the client's rune page and the rune guide that goes with it.

use serde::Serialize;

use super::client_pages::{take_client_page, ReadPages, WantedPages};
use super::progress::{Progress, Worked};
use crate::runes::{GuideEnemy, RuneGuide, RuneGuideQuery};
use crate::builds::Setup;
use crate::plan::{put, Plan};
use crate::{rune_guide, Build, BuildRequest, Db, EngineError, Field};

#[derive(Debug, Serialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
pub struct Kit {
    pub build: Build,
    pub guide: RuneGuide,
}

/// A kit, or why there is none: the rest of the screen still has its answer.
#[derive(Debug, Default, Serialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(test, derive(ts_rs::TS))]
pub struct KitAnswer {
    pub kit: Option<Kit>,
    #[cfg_attr(test, ts(type = "string | null"))]
    pub kit_error: Option<EngineError>,
    pub wanted_pages: Option<WantedPages>,
    pub items: Worked,
}

impl KitAnswer {
    /// Nothing was asked for, so nothing is on the way either.
    pub fn nothing() -> Self {
        KitAnswer { items: Worked { progress: Progress::Whole, question: None }, ..KitAnswer::default() }
    }
}

/// The id of the build's keystone, if it has runes.
pub fn keystone_of(build: &Build) -> Option<f64> {
    let runes = build.runes.as_ref()?;
    runes.selected_perk_ids.first().map(|&id| f64::from(id))
}

pub fn guide_for(db: &Db, keystones: Vec<Option<f64>>, enemies: Vec<Option<GuideEnemy>>) -> Result<RuneGuide, EngineError> {
    rune_guide(db, &RuneGuideQuery { keystones: Field::Value(keystones), enemies: Field::Value(enemies) })
}

/// The build asked for, against one lane opponent: the guide covers its keystone and theirs as a
/// champion of their class typically plays it. `plan`: what to buy, as far as it is worked out.
pub fn lane_kit(db: &Db, request: &BuildRequest, pages: &ReadPages, plan: Option<&Plan>) -> KitAnswer {
    let answer = || -> Result<KitAnswer, EngineError> {
        let mut build = Setup::of(db, request)?.build(db, request)?;
        if let Some(plan) = plan {
            put(db, &mut build, plan, None)?;
        }
        let wanted_pages = take_client_page(db, &mut build, pages);
        let keystones = keystone_of(&build).map(Some).into_iter().collect();
        let opponent = request.enemy_id.value().filter(|id| !id.is_empty());
        let enemies = opponent.map(|id| {
            let champion_id = Field::Value(id.clone());
            Some(GuideEnemy { champion_id, role: request.role.clone(), keystone: Field::Absent })
        });
        let guide = guide_for(db, keystones, enemies.into_iter().collect())?;
        let items = Worked { progress: Progress::of(plan), question: None };
        Ok(KitAnswer { kit: Some(Kit { build, guide }), kit_error: None, wanted_pages, items })
    };
    answer().unwrap_or_else(|error| KitAnswer { kit_error: Some(error), ..KitAnswer::nothing() })
}
