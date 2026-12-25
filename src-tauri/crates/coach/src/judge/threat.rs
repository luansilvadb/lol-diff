//! Which enemies are the ones who find me.

use advisor::Met;

/// An enemy who beats me by this many seconds more is e times as likely to be who finds me alone:
/// what explains best who it was in 116 real encounters (16 with all the matches, 20 without the
/// odd ones). How far each one can get explained nothing: it only made the guess worse. Neither
/// does the margin tell whom I find.
const SECONDS: f64 = 18.0;

/// `often` is how often each enemy is in encounters of each kind, `margin` how my fight alone
/// against it goes.
pub(crate) fn hunting(often: Met, margin: f64) -> Met {
    let times = (-margin / SECONDS).exp();
    Met {
        finds: often.finds.map(|share| share * times),
        ..often
    }
}
