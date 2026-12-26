//! Who fights beside and against a pair of picks while they are measured: a few of the champions
//! that stand for each lane, always the same ones, so that two picks are told apart by themselves
//! and not by their company.

use std::collections::BTreeMap;

use advisor::Lane;
use combat::Scene;

use super::shape::Shape;
use super::stand::Stand;
use crate::known::LANES;
use crate::lineup::draws;
use crate::typical::Typical;

/// By champion and place of the lane in `LANES`.
pub(super) type Field = BTreeMap<(String, usize), Stand>;

pub(super) fn place(lane: Lane) -> usize {
    LANES
        .iter()
        .position(|&one| one == lane)
        .unwrap_or_default()
}

/// The company: by side, team and lane.
pub(super) struct Company<'a>([Vec<Vec<Option<&'a Stand>>>; 2]);

impl<'a> Company<'a> {
    pub fn new(typical: &Typical, field: &'a Field, teams: usize) -> Company<'a> {
        let side = |side: usize| {
            let seats = LANES
                .iter()
                .enumerate()
                .map(|(at, &lane)| draws(typical.cast(lane), side * LANES.len() + at, teams));
            let seats: Vec<Vec<Option<&str>>> = seats.collect();
            let team = |team: usize| {
                let stand = |(at, names): (usize, &Vec<Option<&str>>)| {
                    field.get(&(names[team]?.to_string(), at))
                };
                seats.iter().enumerate().map(stand).collect()
            };
            (0..teams).map(team).collect()
        };
        Company([side(0), side(1)])
    }

    /// `many` people for a fight of `shape` beside those who sit in `taken`, from the team `team` of
    /// one side. In a lane, only who shares it.
    pub fn beside(
        &self,
        (side, team): (usize, usize),
        shape: &Shape,
        taken: &[usize],
        many: usize,
    ) -> Vec<&'a Stand> {
        let lanes = LANES.len();
        let bottom = [place(Lane::Bottom), place(Lane::Support)];
        // Each team leaves other lanes out.
        let turned = (0..lanes).map(|step| (team + step) % lanes);
        let free = turned.filter(|at| !taken.contains(at));
        let free = free.filter(|at| shape.scene != Scene::Lane || bottom.contains(at));
        free.filter_map(|at| self.0[side][team][at])
            .take(many)
            .collect()
    }
}
