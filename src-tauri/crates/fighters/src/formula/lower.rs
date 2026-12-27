use combat::Term;
use gamedata::kit::{Formula, Scope, Stat, StatRef};

use super::expand::{at, expand, Product};
use super::number::own;
use super::stat::{follows_health, moves, scope, stat};
use crate::context::Ctx;

/// `formula` at `rank`, as the simulator takes it.
pub(crate) fn lower(ctx: &Ctx, formula: &Formula, rank: u8) -> combat::Formula {
    let whole = Product { coef: 1.0, stats: Vec::new(), most: None };
    let mut products = Vec::with_capacity(formula.terms.len());
    expand(ctx, formula, rank, &whole, &mut products);

    let mut out =
        combat::Formula { floor: at(&formula.min, rank), ceiling: at(&formula.max, rank), ..Default::default() };
    // A bound on one part can only be kept when that part is the whole of it.
    if let [only] = products.as_slice() {
        if let Some((most, outside)) = only.most {
            let ceiling = only.stats[..outside].iter().map(|of| own(&ctx.stats(), of)).product::<f64>() * most;
            out.ceiling = Some(out.ceiling.map_or(ceiling, |held| held.min(ceiling)));
        }
    }
    for product in products {
        add(ctx, product, &mut out);
    }
    out
}

fn add(ctx: &Ctx, product: Product, out: &mut combat::Formula) {
    let Product { mut coef, mut stats, .. } = product;
    // Read by the simulator without its scope.
    let bonus_crit = |of: &StatRef| of.stat == Stat::CritDamage && of.scope != Scope::Total;
    // Of two factors that move during the fight the simulator follows one and holds the other where
    // it started, and health someone is missing starts at nothing: that is the one to follow.
    if stats.len() > 1 && stats.iter().any(follows_health) {
        let known = ctx.stats();
        stats.retain(|of| {
            let own_power = matches!(of.stat, Stat::AttackDamage | Stat::AbilityPower) && !of.target;
            if own_power {
                coef *= own(&known, of);
            }
            !own_power
        });
    }
    if stats.len() > 2 || stats.iter().any(bonus_crit) {
        // The simulator multiplies two stats at most: those that do not move become numbers.
        let known = ctx.stats();
        let mut kept = 0;
        stats.retain(|of| {
            if moves(of) && kept < 2 {
                kept += 1;
                return true;
            }
            coef *= own(&known, of);
            false
        });
    }
    if coef == 0.0 {
        return;
    }
    // The simulator would read the energy that stands where mana does.
    if !ctx.who.uses_mana && stats.iter().any(|of| of.stat == Stat::Mana && !of.target) {
        return;
    }
    let read = |of: &StatRef| (stat(of.stat), scope(of.scope), of.target);
    match stats.as_slice() {
        [] => out.flat += coef,
        [first, rest @ ..] => {
            let (stat, scope, target) = read(first);
            out.terms.push(Term { coef, stat, scope, target, times: rest.first().map(read) });
        }
    }
}

/// The same amount, `times` over.
pub(crate) fn scaled(mut formula: combat::Formula, times: f64) -> combat::Formula {
    if times == 1.0 {
        return formula;
    }
    formula.flat *= times;
    formula.per_level *= times;
    formula.per_stack *= times;
    formula.terms.iter_mut().for_each(|term| term.coef *= times);
    formula.floor = formula.floor.map(|floor| floor * times);
    formula.ceiling = formula.ceiling.map(|ceiling| ceiling * times);
    formula
}

/// Two amounts as one. Bounds are lost, as a sum of bounded parts has no single bound.
pub(crate) fn sum(mut one: combat::Formula, other: combat::Formula) -> combat::Formula {
    one.flat += other.flat;
    one.per_level += other.per_level;
    one.per_stack += other.per_stack;
    one.terms.extend(other.terms);
    (one.floor, one.ceiling) = (None, None);
    one
}
