//! Opens a formula into plain products of stats, with every number already multiplied in.

use gamedata::gear::GearStat;
use gamedata::kit::{Factor, Formula, Scope, Stat, StatRef};

use super::number::{number, of_gear};
use super::stat::moves;
use crate::context::Ctx;
use crate::left_out::{LeftOut, Why};

/// Share of its mana a fighter lacks on average, for what grows with it.
const MISSING_MANA: f64 = 0.3;

#[derive(Clone, Debug)]
pub(super) struct Product {
    pub coef: f64,
    pub stats: Vec<StatRef>,
    /// Where a part of the product has a bound: what the numbers come to at the bound, and how
    /// many of `stats` (the first ones) are outside that part.
    pub most: Option<(f64, usize)>,
}

pub(super) fn at(list: &[f64], n: u8) -> Option<f64> {
    list.get(usize::from(n.max(1)) - 1).or(list.last()).copied()
}

/// Every product of `formula` times `outer`, bounds of the whole left to the caller.
pub(super) fn expand(ctx: &Ctx, formula: &Formula, rank: u8, outer: &Product, out: &mut Vec<Product>) {
    for term in &formula.terms {
        let base = at(&term.coef, rank).unwrap_or(0.0) * at(&term.level, ctx.who.level).unwrap_or(1.0);
        let mut product = Product { coef: outer.coef * base, ..outer.clone() };
        let mut open = None;
        for factor in &term.factors {
            match factor {
                Factor::Stat(stat) => product.stats.push(*stat),
                Factor::Stacks(name) => count(ctx, name, &mut product),
                Factor::Part(part) if fixed(part) => product.coef *= number(ctx, part, rank),
                Factor::Part(part) => open = Some(part),
            }
        }
        if product.coef == 0.0 {
            continue;
        }
        let Some(part) = open else {
            out.push(product);
            continue;
        };
        // A part that moves with the fight: its own bound is kept when it is a single product,
        // which is the only shape the sheets have.
        if part.terms.len() == 1 {
            product.most = at(&part.max, rank).map(|most| (product.coef * most, product.stats.len()));
        }
        expand(ctx, part, rank, &product, out);
    }
}

/// Whether nothing inside a bounded part moves during a fight.
fn fixed(part: &Formula) -> bool {
    let still = |factor: &Factor| match factor {
        Factor::Stat(stat) => !moves(stat),
        Factor::Stacks(_) => true,
        Factor::Part(part) => fixed(part),
    };
    part.terms.iter().all(|term| term.factors.iter().all(still))
}

fn count(ctx: &Ctx, name: &str, product: &mut Product) {
    let mana = StatRef { stat: Stat::Mana, scope: Scope::Total, target: false };
    if name == format!("{:?}", GearStat::CurrentMana) {
        product.stats.push(mana);
    } else if name == format!("{:?}", GearStat::MissingMana) {
        product.coef *= MISSING_MANA;
        product.stats.push(mana);
    } else if let Some(known) = ctx.who.count(name) {
        product.coef *= known;
    } else if let Some(value) = of_gear(ctx, name) {
        product.coef *= value;
    } else {
        product.coef = 0.0;
        ctx.note(|| LeftOut::new(name, "a count no one gave a figure for", Why::UnknownCount, 0.0));
    }
}
