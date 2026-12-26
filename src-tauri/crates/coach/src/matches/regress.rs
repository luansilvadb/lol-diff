//! How much more often a match is won for each point of some figure, everything else that is told
//! being equal, among people with the same champion in the same lane at the same minute.

use std::collections::BTreeMap;

use crate::clashes::{solve, spread, Score};

/// One bag. What does not differ inside its group says nothing.
#[derive(Clone, Copy, Debug)]
pub struct Row<const N: usize> {
    /// The ten of a match win and lose together: they are one proof, not ten.
    pub game: u32,
    pub group: u32,
    pub figures: [f64; N],
    pub won: f64,
}

/// Groups with fewer than this say more about themselves than about the figures.
const LEAST: usize = 8;

/// Two columns that say the same share what they say: without this they would get huge weights that
/// cancel each other.
const PULL: f64 = 1e-6;

type Square<const N: usize> = [[f64; N]; N];

/// `rows` less the mean of their group; `None` for those of a group too small to count.
fn centred<const N: usize>(rows: &[Row<N>]) -> Vec<Option<Row<N>>> {
    let mut groups: BTreeMap<u32, (usize, [f64; N], f64)> = BTreeMap::new();
    for row in rows {
        let (count, sums, won) = groups.entry(row.group).or_insert((0, [0.0; N], 0.0));
        *count += 1;
        *won += row.won;
        sums.iter_mut()
            .zip(row.figures)
            .for_each(|(sum, one)| *sum += one);
    }
    let centre = |row: &Row<N>| {
        let (count, sums, won) = groups.get(&row.group).filter(|group| group.0 >= LEAST)?;
        let count = *count as f64;
        let mut row = *row;
        row.figures
            .iter_mut()
            .zip(sums)
            .for_each(|(one, sum)| *one -= sum / count);
        row.won -= won / count;
        Some(row)
    };
    rows.iter().map(centre).collect()
}

pub(super) fn dot<const N: usize>(one: &[f64; N], other: &[f64; N]) -> f64 {
    one.iter().zip(other).map(|(a, b)| a * b).sum()
}

fn squares<const N: usize>(all: impl Iterator<Item = [f64; N]>) -> Square<N> {
    let mut squares = [[0.0; N]; N];
    for figures in all {
        for (line, one) in squares.iter_mut().zip(figures) {
            line.iter_mut()
                .zip(figures)
                .for_each(|(sum, other)| *sum += one * other);
        }
    }
    squares
}

fn products<const N: usize>(all: impl Iterator<Item = ([f64; N], f64)>) -> [f64; N] {
    let mut sums = [0.0; N];
    for (figures, one) in all {
        sums.iter_mut()
            .zip(figures)
            .for_each(|(sum, figure)| *sum += figure * one);
    }
    sums
}

/// `rows` without what their group and `equal`, a line for each of them, already say of every
/// figure and of who won.
pub fn levelled<const N: usize, const K: usize>(
    rows: &[Row<N>],
    equal: &[[f64; K]],
) -> Vec<Row<N>> {
    let context = rows.iter().zip(equal).map(|(row, equal)| Row {
        game: row.game,
        group: row.group,
        figures: *equal,
        won: 0.0,
    });
    let context = centred(&context.collect::<Vec<Row<K>>>());
    let both = centred(rows).into_iter().zip(context);
    let both: Vec<(Row<N>, [f64; K])> = both
        .filter_map(|(row, equal)| Some((row?, equal?.figures)))
        .collect();
    let mut square = squares(both.iter().map(|(_, equal)| *equal));
    for (at, line) in square.iter_mut().enumerate() {
        line[at] *= 1.0 + PULL;
    }
    let said = |of: &dyn Fn(&Row<N>) -> f64| -> [f64; K] {
        solve(
            square,
            products(both.iter().map(|(row, equal)| (*equal, of(row)))),
        )
    };
    let won = said(&|row| row.won);
    let figures: [[f64; K]; N] = std::array::from_fn(|at| said(&|row| row.figures[at]));
    let left = |(row, equal): &(Row<N>, [f64; K])| {
        let mut row = *row;
        row.won -= dot(&won, equal);
        row.figures
            .iter_mut()
            .zip(&figures)
            .for_each(|(one, said)| *one -= dot(said, equal));
        row
    };
    both.iter().map(left).collect()
}

/// The weights that leave least over, and the products they were solved from.
pub(super) fn weights<const N: usize>(rows: &[Row<N>]) -> ([f64; N], Square<N>) {
    let squares = squares(rows.iter().map(|row| row.figures));
    let sums = products(rows.iter().map(|row| (row.figures, row.won)));
    (solve(squares, sums), squares)
}

/// What a point of each figure of `levelled` rows adds to the chance of winning, with all of them
/// side by side.
pub fn regress<const N: usize>(rows: &[Row<N>]) -> [Score; N] {
    let (weights, squares) = weights(rows);
    let mut pulls: BTreeMap<u32, [f64; N]> = BTreeMap::new();
    for row in rows {
        let left = row.won - dot(&weights, &row.figures);
        let pull = pulls.entry(row.game).or_insert([0.0; N]);
        pull.iter_mut()
            .zip(row.figures)
            .for_each(|(sum, one)| *sum += one * left);
    }
    std::array::from_fn(|at| {
        let one = solve(
            squares,
            std::array::from_fn(|n| f64::from(u8::from(n == at))),
        );
        Score {
            mean: weights[at],
            doubt: spread(pulls.values().map(|pull| dot(&one, pull))),
            count: rows.len(),
        }
    })
}
