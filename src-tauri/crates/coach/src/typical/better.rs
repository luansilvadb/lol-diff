//! How two orders of the same champion compare, over the match an average player has.

use advisor::Kind;

use super::simple::{Trial, READY};

impl Trial<'_, '_> {
    /// How much better `new` is than `old` in the same fights, as a share of what `old` brings over
    /// holding nothing: each as it stands when an average player has each of its items.
    pub fn better(&self, new: &[u32], old: &[u32]) -> f64 {
        let boots = |id: u32| {
            let item = self.judge.book.catalog.get(id);
            item.is_some_and(|item| item.kind == Kind::Boots)
        };
        let held = |order: &[u32], place: usize| {
            let mut items = 0;
            let ready = order.iter().take_while(|&&id| {
                items += usize::from(!boots(id));
                items <= place + 1
            });
            ready.copied().collect::<Vec<u32>>()
        };
        let value = |order: &[u32]| -> f64 {
            let places = READY.into_iter().enumerate();
            places
                .map(|(place, minute)| self.value(&held(order, place), minute))
                .sum()
        };
        // Each item has what it has to prove at the moments it is held, as the fights do.
        let catalog = &self.judge.book.catalog;
        let doubt = |order: &[u32]| -> f64 {
            let places = 0..READY.len();
            places
                .map(|place| self.handicap.path(catalog, &[], &held(order, place)))
                .sum()
        };
        let (nothing, before) = (value(&[]), value(old));
        let ahead = value(new) - doubt(new) - (before - doubt(old));
        ahead / (before - nothing).max(f64::MIN_POSITIVE)
    }
}
