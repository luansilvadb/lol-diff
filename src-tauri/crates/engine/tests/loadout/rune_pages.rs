//! Which of the client's recommended pages is closest to ours.

use engine::loadout::ClientPage;
use engine::{closest_page, RunePage};
use serde_json::json;

use crate::common::parse;

#[test]
fn the_closest_client_recommended_rune_page_wins() {
    let page = |keystone: u32, primary: u32, sub: u32| {
        json!({ "primaryStyleId": primary, "subStyleId": sub, "selectedPerkIds": [keystone, 1, 2, 3, 4, 5, 6, 7, 8] })
    };
    let pages: Vec<ClientPage> =
        parse(json!([page(8005, 8000, 8300), page(8010, 8000, 8300), page(9923, 8100, 8000)]));
    let ours: RunePage = parse(page(8010, 8000, 8400));
    assert_eq!(closest_page(&pages, &ours).unwrap().selected_perk_ids[0], Some(8010.0));
    assert!(closest_page::<ClientPage>(&[], &ours).is_none());
}
