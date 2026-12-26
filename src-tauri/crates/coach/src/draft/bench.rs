//! Puts a pair of picks through every kind of fight, against each other or side by side.

use advisor::Lane;
use combat::{Fighter, Scene};

use super::clock::Often;
use super::company::{place, Company};
use super::shape::{shapes, Shape};
use super::stand::Stand;
use super::table::Scenes;
use crate::known::LANES;

fn index(scene: Scene) -> usize {
    match scene {
        Scene::Lane => 0,
        Scene::Encounter => 1,
        Scene::TeamFight => 2,
    }
}

/// What a pair comes to for one of the two: over every fight, and with each fight counted by how
/// likely the other is to be in it.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(super) struct Told {
    pub all: Scenes,
    pub there: Scenes,
}

impl Told {
    fn add(&mut self, shape: &Shape, ally: bool, seconds: f64) {
        let scene = index(shape.scene);
        self.all[scene] += seconds;
        self.there[scene] += seconds * shape.there(ally);
    }
}

pub(super) struct Bench<'a> {
    pub company: Company<'a>,
    /// By place of the lane.
    pub often: [Often; LANES.len()],
    /// Teams of company a pair is met in.
    pub teams: usize,
}

/// People to a side of the lane the two share, if they do.
fn shared(one: Lane, other: Lane) -> Option<usize> {
    let bottom = |lane| matches!(lane, Lane::Bottom | Lane::Support);
    match (one, other) {
        _ if bottom(one) && bottom(other) => Some(2),
        _ if one == other => Some(1),
        _ => None,
    }
}

fn team(first: &[&Stand], rest: &[&Stand], minute: usize) -> Vec<Fighter> {
    let alone = first.len() + rest.len() == 1;
    let all = first.iter().chain(rest);
    all.map(|stand| stand.at(minute, alone).clone()).collect()
}

impl Bench<'_> {
    /// One against the other: what it comes to for each.
    pub fn against(&self, one: (&Stand, Lane), other: (&Stand, Lane)) -> [Told; 2] {
        let mut out = [Told::default(); 2];
        let seats = [place(one.1), place(other.1)];
        for shape in shapes(shared(one.1, other.1)) {
            let seen = [shape, shape.mirrored()];
            let often = [0, 1].map(|side: usize| self.often[seats[side]].fights(&seen[side]));
            // A duel has no company to change.
            let teams = if shape.mine + shape.theirs == 2 {
                1
            } else {
                self.teams
            };
            for turn in 0..teams {
                let beside = |side: usize, seat, many| {
                    self.company.beside((side, turn), &shape, &[seat], many)
                };
                let mine = team(&[one.0], &beside(0, seats[0], shape.mine - 1), shape.minute);
                let theirs = team(
                    &[other.0],
                    &beside(1, seats[1], shape.theirs - 1),
                    shape.minute,
                );
                let margin = shape.margin(&mine, &theirs) / teams as f64;
                out[0].add(&seen[0], false, often[0] * margin);
                out[1].add(&seen[1], false, -often[1] * margin);
            }
        }
        out
    }

    /// The two on one side: what it comes to for each.
    pub fn beside(&self, one: (&Stand, Lane), other: (&Stand, Lane)) -> [Told; 2] {
        let mut out = [Told::default(); 2];
        let seats = [place(one.1), place(other.1)];
        let shapes = shapes(shared(one.1, other.1)).into_iter();
        for shape in shapes.filter(|shape| shape.mine > 1) {
            let often = seats.map(|seat| self.often[seat].fights(&shape));
            for turn in 0..self.teams {
                let mates = self
                    .company
                    .beside((0, turn), &shape, &seats, shape.mine - 2);
                let foes = self.company.beside((1, turn), &shape, &[], shape.theirs);
                let mine = team(&[one.0, other.0], &mates, shape.minute);
                let margin = shape.margin(&mine, &team(&[], &foes, shape.minute));
                for (told, often) in out.iter_mut().zip(often) {
                    told.add(&shape, true, often * margin / self.teams as f64);
                }
            }
        }
        out
    }
}
