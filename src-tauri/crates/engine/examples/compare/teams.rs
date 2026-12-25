//! The teams both engines are asked about, drawn from who is really played in each lane.

use engine::builds::{class_of, item_style};
use engine::{Db, ItemStyle};
use gamedata::Champion;

pub const LANES: [&str; 5] = ["TOP", "JUNGLE", "MIDDLE", "BOTTOM", "SUPPORT"];

pub struct Team {
    pub name: &'static str,
    /// In the order of the lanes.
    pub champions: Vec<String>,
}

fn rate(champion: &Champion, lane: &str) -> f64 {
    champion.position_rates.as_ref().and_then(|rates| rates.get(lane).copied()).unwrap_or(0.0)
}

pub fn main_lane(champion: &Champion) -> Option<&'static str> {
    LANES.into_iter().max_by(|a, b| rate(champion, a).total_cmp(&rate(champion, b)))
}

fn style(champion: &Champion, lane: &str) -> ItemStyle {
    item_style(champion, class_of(champion, Some(lane)), Some(lane))
}

fn physical(style: ItemStyle) -> bool {
    use ItemStyle as S;
    matches!(style, S::Marksman | S::AssassinAd | S::Bruiser | S::Onhit | S::CritFighter | S::CasterAd)
}

fn magic(style: ItemStyle) -> bool {
    use ItemStyle as S;
    matches!(style, S::MageBurst | S::MageBattle | S::MageArtillery | S::ApBruiser | S::ApAttacker)
}

fn tough(style: ItemStyle) -> bool {
    matches!(style, ItemStyle::Tank | ItemStyle::SupportTank)
}

/// In each lane the champion played most there that `fits`, nobody twice. A lane nobody fits in
/// has whoever is played most.
fn team(db: &Db, name: &'static str, fits: fn(ItemStyle) -> bool) -> Team {
    let mut champions: Vec<String> = Vec::new();
    for lane in LANES {
        let free = db.champions().iter().filter(|c| !champions.contains(&c.id) && rate(c, lane) > 0.0);
        let best = free.max_by(|a, b| {
            let key = |c: &Champion| (fits(style(c, lane)), rate(c, lane));
            let ((a_fits, a), (b_fits, b)) = (key(a), key(b));
            a_fits.cmp(&b_fits).then(a.total_cmp(&b))
        });
        champions.extend(best.map(|c| c.id.clone()));
    }
    Team { name, champions }
}

/// The common one first: it is also everyone's own team.
pub fn teams(db: &Db) -> Vec<Team> {
    vec![
        team(db, "comum", |_| true),
        team(db, "muito dano físico", physical),
        team(db, "muito dano mágico", magic),
        team(db, "muita resistência", tough),
    ]
}
