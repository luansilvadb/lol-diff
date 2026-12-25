//! What every answer says about itself: the database it was worked out with, so a screen drops
//! one from a base it no longer shows.

use serde::Serialize;

#[derive(Debug, Serialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
pub struct Answered<T> {
    pub release: u32,
    pub revision: u32,
    pub answer: T,
}
