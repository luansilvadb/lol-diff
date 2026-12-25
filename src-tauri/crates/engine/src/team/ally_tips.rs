//! How the player, from their role and champion, plays with each ally.

use gamedata::Champion;
use serde::{Deserialize, Serialize};

use super::predicates::{has, has_cc, is_frontline, is_squishy_carry, DIVE, ENGAGE, GANKABLE, SIDE_LANES};
use crate::attributes::ChampionNumbers;
use crate::{Db, Field, ParamValue, TextKey};

const MAX_TIPS: usize = 2;

/// A seat of the draft as the request names it.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
#[serde(rename_all = "camelCase")]
#[cfg_attr(test, ts(rename = "SeatPick"))]
pub struct Pick {
    #[serde(default, skip_serializing_if = "Field::is_absent")]
    #[cfg_attr(test, ts(as = "Option<String>", optional = nullable))]
    pub champion_id: Field<String>,
    #[serde(default, skip_serializing_if = "Field::is_absent")]
    #[cfg_attr(test, ts(as = "Option<String>", optional = nullable))]
    pub role: Field<String>,
}

/// A seat resolved against the database; the champion and the role may be missing.
#[derive(Clone, Copy)]
pub struct Seat<'a> {
    pub champion: Option<&'a Champion>,
    pub role: Option<&'a str>,
}

#[derive(Clone, Debug, PartialEq, Serialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub struct AllyTip {
    pub champion_id: String,
    pub role: Option<String>,
    #[cfg_attr(test, ts(type = "TextKey[]"))]
    pub tips: Vec<TextKey>,
}

/// A tip's translation key and when it applies: to the player (`Seat`) next to an ally.
pub type AllyRule = (&'static str, fn(&Seat, &Champion, Option<&str>) -> bool);

fn is(role: Option<&str>, wanted: &str) -> bool {
    role == Some(wanted)
}

fn among(role: Option<&str>, lanes: &[&str]) -> bool {
    role.is_some_and(|role| lanes.contains(&role))
}

/// In priority order: duo lane first, then the jungler's lanes, then teamfight roles. A rule
/// that needs a value the player's seat lacks does not apply.
pub const ALLY_RULES: &[AllyRule] = &[
    ("tip.stayWithEnchanter", |me, ally, _| is(me.role, "BOTTOM") && has(Some(ally), &["ENCHANTER"])),
    ("tip.followCatch", |me, ally, _| is(me.role, "BOTTOM") && has(Some(ally), &["CATCHER"])),
    ("tip.peelForCarry", |me, ally, role| {
        let carry = is(role, "BOTTOM") || has(Some(ally), &["MARKSMAN"]);
        is(me.role, "SUPPORT") && has(me.champion, &["ENCHANTER", "WARDEN"]) && carry
    }),
    ("tip.engageForCarry", |me, ally, _| has(me.champion, ENGAGE) && is_squishy_carry(Some(ally))),
    ("tip.waitForEngage", |me, ally, _| {
        (is(me.role, "BOTTOM") || is_squishy_carry(me.champion)) && has(Some(ally), &["VANGUARD"])
    }),
    ("tip.gankCc", |me, ally, role| is(me.role, "JUNGLE") && among(role, GANKABLE) && has_cc(Some(ally))),
    ("tip.coverImmobile", |me, ally, role| {
        is(me.role, "JUNGLE") && among(role, SIDE_LANES) && ally.rating("mobility") <= 1.0
    }),
    ("tip.skirmishMid", |me, ally, role| is(me.role, "JUNGLE") && is(role, "MIDDLE") && has(Some(ally), DIVE)),
    ("tip.playForGanks", |me, ally, role| {
        let ganks = has_cc(Some(ally)) || has(Some(ally), &["DIVER", "ASSASSIN", "VANGUARD"]);
        among(me.role, SIDE_LANES) && is(role, "JUNGLE") && ganks
    }),
    ("tip.behindFrontline", |me, ally, _| is_squishy_carry(me.champion) && is_frontline(Some(ally))),
    ("tip.setUpDive", |me, ally, _| has_cc(me.champion) && has(Some(ally), &["ASSASSIN", "DIVER"])),
    ("tip.pokeFirst", |me, ally, _| {
        let pokes = ally.ability_trait("longRange") >= 2.0 || has(Some(ally), &["ARTILLERY"]);
        me.champion.is_some_and(|c| c.attack_type == "MELEE") && pokes
    }),
    ("tip.fightNearEnchanter", |me, ally, _| {
        me.champion.is_some() && !is(me.role, "BOTTOM") && has(Some(ally), &["ENCHANTER"])
    }),
];

fn tips_for(me: &Seat, ally: &Champion, role: Option<&str>) -> Vec<TextKey> {
    let applying = ALLY_RULES.iter().filter(|(_, applies)| applies(me, ally, role));
    let tip = |(key, _): &AllyRule| TextKey::with(*key, [("champ", ParamValue::from(ally.id.as_str()))]);
    applying.take(MAX_TIPS).map(tip).collect()
}

// A known role, else the champion's most played one.
fn role_of<'a>(champion: Option<&'a Champion>, role: &'a Field<String>) -> Option<&'a str> {
    let given = role.value().map(String::as_str).filter(|role| !role.is_empty());
    given.or_else(|| champion?.positions.first().map(String::as_str).filter(|role| !role.is_empty()))
}

pub(super) fn champion_of<'a>(db: &'a Db, pick: &Pick) -> Option<&'a Champion> {
    pick.champion_id.value().filter(|id| !id.is_empty()).and_then(|id| db.champion(id))
}

/// Every ally with at least one tip; empty slots, unknown champions and the player's own
/// champion are skipped.
pub fn ally_tips<'a>(db: &Db, me: &Pick, allies: impl IntoIterator<Item = &'a Pick>) -> Vec<AllyTip> {
    let champion = champion_of(db, me);
    let mine = Seat { champion, role: role_of(champion, &me.role) };
    let tip = |ally: &Pick| {
        if ally.champion_id == me.champion_id {
            return None;
        }
        let champion = champion_of(db, ally)?;
        let role = role_of(Some(champion), &ally.role);
        let tips = tips_for(&mine, champion, role);
        let found = AllyTip { champion_id: champion.id.clone(), role: role.map(str::to_string), tips };
        (!found.tips.is_empty()).then_some(found)
    };
    allies.into_iter().filter_map(tip).collect()
}
