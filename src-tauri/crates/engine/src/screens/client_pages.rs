//! The rune pages the League client recommends for a champion: a build takes the one closest to
//! its own, so it is a page the player is also offered in champion select. Reading them is the
//! app's job; pages not read yet are asked for.

use serde::Serialize;

use crate::loadout::ClientPage;
use crate::{closest_page, Build, Db, Field, JsMap, RecommendedRunes};

/// The pages read so far for the champion, by role ("" without one); null without a client.
pub type ReadPages = Option<JsMap<Option<Vec<ClientPage>>>>;

/// The pages to read before the build is final.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(test, derive(ts_rs::TS))]
pub struct WantedPages {
    pub champion_key: u32,
    #[cfg_attr(test, ts(type = "Role | null"))]
    pub role: Option<String>,
}

fn number(value: Option<f64>) -> u32 {
    value.unwrap_or_default() as u32
}

fn runes_of(page: &ClientPage) -> RecommendedRunes {
    let id = |field: &Field<f64>| number(field.value().copied());
    RecommendedRunes {
        primary_style_id: id(&page.primary_style_id),
        sub_style_id: id(&page.sub_style_id),
        selected_perk_ids: page.selected_perk_ids.iter().map(|&perk| number(perk)).collect(),
        reasons: vec!["loadout.riotPage".to_string()],
    }
}

/// Puts the client's closest page in the build. Answers what must be read first when the pages of
/// the build's role are not there yet.
pub fn take_client_page(db: &Db, build: &mut Build, pages: &ReadPages) -> Option<WantedPages> {
    let pages = pages.as_ref()?;
    let ours = build.runes.as_ref()?;
    let champion = db.champion(&build.champion_id)?;
    let Some(read) = pages.get(build.role.as_deref().unwrap_or_default()) else {
        return Some(WantedPages { champion_key: champion.key, role: build.role.clone() });
    };
    let ours = crate::RunePage {
        primary_style_id: ours.primary_style_id,
        sub_style_id: ours.sub_style_id,
        selected_perk_ids: ours.selected_perk_ids.clone(),
    };
    if let Some(closest) = closest_page(read.as_deref().unwrap_or_default(), &ours) {
        build.runes = Some(runes_of(closest));
    }
    None
}
