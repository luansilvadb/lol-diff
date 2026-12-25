//! What each of the ten fights at a minute.

use advisor::{encounters, scene_weights, Situation};
use combat::Scene;

use crate::judge::{hunting, meetings, met_by, team_fights, Meeting};
use crate::known::LANES;
use crate::signals::usual_towers;

/// Who fights in each lane, by place in the team: teams stand in the order of `LANES`.
const IN_LANE: [&[usize]; 4] = [&[0], &[1], &[2], &[3, 4]];

/// A fight of someone's, by place in the team, and how often it comes up a minute.
pub(super) struct Own {
    pub scene: Scene,
    pub mine: Vec<usize>,
    pub theirs: Vec<usize>,
    pub finds: bool,
    pub often: f64,
}

/// Everything the one at `place` fights at this minute. `leads` is what the enemies have over the
/// usual gold, and `usual` a match nobody knows anything of.
pub(super) fn own(
    place: usize,
    margins: &[f64],
    leads: &[f64],
    minute: f64,
    usual: Situation,
) -> Vec<Own> {
    let lane = LANES[place];
    let situation = Situation {
        towers_down: usual_towers(minute),
        leads: leads.to_vec(),
        ..usual
    };
    let [in_lane, encounter, team] = scene_weights(lane, minute, &situation, minute);
    let others: Vec<usize> = (0..LANES.len()).filter(|&at| at != place).collect();
    let allies = others.iter().map(|&at| met_by(LANES[at], minute)).collect();
    let enemies = LANES.iter().zip(margins);
    let enemies = enemies.map(|(&lane, &margin)| hunting(met_by(lane, minute), margin));
    let mine = |leads: &[f64]| encounters(lane, minute, leads, minute);
    let seated = |meeting: Meeting, often: f64| Own {
        scene: meeting.scene,
        mine: [place]
            .into_iter()
            .chain(meeting.allies.iter().map(|&at| others[at]))
            .collect(),
        theirs: meeting.enemies,
        finds: meeting.finds,
        often: often * meeting.share,
    };
    let met = meetings(&mine(&[]), &mine(leads), &[allies], &[enemies.collect()]);
    let met = met.into_iter().map(|meeting| seated(meeting, encounter));
    let teams = team_fights(1, lane, minute).into_iter();
    let mut out: Vec<Own> = met
        .chain(teams.map(|meeting| seated(meeting, team)))
        .collect();
    let company = IN_LANE.iter().find(|places| places.contains(&place));
    let company = company.copied().unwrap_or_default();
    // Myself first, as everywhere.
    let mine = [place]
        .into_iter()
        .chain(company.iter().copied().filter(|&at| at != place));
    out.push(Own {
        scene: Scene::Lane,
        mine: mine.collect(),
        theirs: company.to_vec(),
        finds: false,
        often: in_lane,
    });
    out.retain(|fight| fight.often > 0.0);
    out
}
