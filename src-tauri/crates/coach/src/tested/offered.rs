//! What a question is asked with: of all that is worth weighing, only what may be recommended.

use advisor::Request;

use super::Allowed;
use crate::advise::Question;
use crate::known::Match;
use crate::signals::Cut;

impl Allowed<'_> {
    /// Leaves in a question only what may be recommended, by the `cut` that says what is worth
    /// weighing.
    pub fn narrow(&self, request: &mut Request, cut: &Cut) {
        // An answer from before the table changed would be held on to as it is.
        if let Some(previous) = &mut request.previous {
            previous.order.retain(|&id| self.item(id));
        }
        request.apart = self.apart();
        request.going = self.made.clone();
        request.handicap = self.handicap();
        self.offer(request, &[&cut.kept]);
        let few = request.lets_go(&self.book.catalog);
        if few == 0 {
            return;
        }
        // The cut goes by what most items give me, and what was chosen may be of another way to
        // play: with too little left for that one, all that people build with it is weighed.
        let mut whole = request.clone();
        self.offer(&mut whole, &[&cut.kept, &cut.dropped]);
        if whole.lets_go(&self.book.catalog) < few {
            *request = whole;
        }
    }

    /// Makes what may be recommended of `lists` all there is to choose from.
    fn offer(&self, request: &mut Request, lists: &[&[u32]]) {
        let all = lists.iter().copied().flatten().copied();
        let all: Vec<u32> = all.filter(|&id| self.item(id)).collect();
        request.places = self.places(&all);
        request.candidates = Some(all);
    }
}

impl Question<'_> {
    /// Leaves only what is `allowed`, of all that is worth weighing: whoever tries several pages
    /// asks for the build of each.
    pub fn allow(&mut self, known: &Match, allowed: Allowed) {
        self.request.previous.clone_from(&known.previous);
        let allowed = allowed.holding(known);
        allowed.narrow(&mut self.request, &self.cut);
    }
}
