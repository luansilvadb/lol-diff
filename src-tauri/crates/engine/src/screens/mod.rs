//! What each screen of the app asks and is answered: one call per screen, everything worked out
//! over the same database. The rules that decide something live here; choosing what is in focus or
//! selected is the screen's.

mod advice;
mod answered;
mod buy_list;
mod champion_page;
mod client_pages;
mod draft;
mod draft_request;
mod history;
mod kit;
mod loading;
mod match_build;
mod match_request;
mod match_screen;
mod options;
mod progress;
mod roles;
mod screen_request;
#[cfg(test)]
mod typescript;
mod why_card;

pub use advice::{advice, Advice, AdviceState};
pub use answered::Answered;
pub use buy_list::{buy_steps, BuyStep, StepPart, StepState};
pub use champion_page::{champion_page, ChampionAnswer, ChampionRequest};
pub use client_pages::{ClientPage, ReadPages};
pub use draft::{draft_board, draft_focus, DraftBoard, DraftFocus, DraftFocusRequest};
pub use draft_request::{DraftRequest, DraftSeat};
pub use history::{History, HistoryRequest};
pub use kit::{Kit, KitAnswer};
pub use loading::{headline_tip, loading, LoadingAnswer, LoadingRequest};
pub use match_build::{match_build, MatchBuild};
pub use match_request::{MatchAlly, MatchEnemy, MatchMe, MatchRequest};
pub use match_screen::{match_screen, MatchAnswer};
pub(crate) use options::named_stats;
pub use options::{option_for, reasons_for, ItemOption, Why};
pub use progress::{Asker, Progress, Worked};
pub use roles::{roles, RolesAnswer, RolesRequest};
pub use screen_request::ScreenRequest;
pub use why_card::{FactorKind, WhyCard, WhyFactor, WhyPart, WhyRequest, WhySecond};
