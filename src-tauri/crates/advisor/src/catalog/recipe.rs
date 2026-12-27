//! A target's recipe laid over what is already in the bag.

use super::Catalog;

/// Recipes are at most three deep; the bound only guards against a cycle in bad data.
const MAX_DEPTH: u8 = 5;

#[derive(Clone, Debug)]
pub(crate) struct Node {
    pub id: u32,
    /// Position in the bag of the copy that already covers this node.
    pub owned: Option<usize>,
    pub children: Vec<Node>,
}

impl Catalog {
    /// `id`'s recipe with the parts in `bag` marked. The item itself never counts as owned.
    pub(crate) fn recipe(&self, id: u32, bag: &[u32]) -> Node {
        let mut taken = vec![false; bag.len()];
        self.node(id, bag, &mut taken, 0)
    }

    /// Whether `part` goes into `id`, however deep.
    pub fn uses(&self, id: u32, part: u32) -> bool {
        !self.recipe(id, &[part]).consumed().is_empty()
    }

    fn node(&self, id: u32, bag: &[u32], taken: &mut [bool], depth: u8) -> Node {
        if depth > 0 {
            let mut copies = taken.iter_mut().zip(bag).enumerate();
            if let Some((at, (taken, _))) =
                copies.find(|(_, (taken, held))| !**taken && **held == id)
            {
                *taken = true;
                return Node {
                    id,
                    owned: Some(at),
                    children: Vec::new(),
                };
            }
        }
        // A recipe naming an unknown part is priced whole, not part by part.
        let children = match self.get(id) {
            Some(item) if depth < MAX_DEPTH && item.from.iter().all(|&c| self.get(c).is_some()) => {
                item.from
                    .iter()
                    .map(|&child| self.node(child, bag, taken, depth + 1))
                    .collect()
            }
            _ => Vec::new(),
        };
        Node {
            id,
            owned: None,
            children,
        }
    }
}

impl Node {
    /// Gold still needed to have this node.
    pub fn missing(&self, catalog: &Catalog) -> f64 {
        if self.owned.is_some() {
            return 0.0;
        }
        if self.children.is_empty() {
            return catalog.price(self.id);
        }
        let parts: f64 = self.children.iter().map(|c| c.missing(catalog)).sum();
        catalog.get(self.id).map_or(0.0, |item| item.combine) + parts
    }

    /// Bag positions that buying this node uses up.
    pub fn consumed(&self) -> Vec<usize> {
        let mut out = Vec::new();
        self.collect_owned(&mut out);
        out
    }

    fn collect_owned(&self, out: &mut Vec<usize>) {
        out.extend(self.owned);
        for child in &self.children {
            child.collect_owned(out);
        }
    }

    /// How much of `gold` can already sit in parts below this node, biggest first.
    pub fn placeable(&self, catalog: &Catalog, gold: f64) -> f64 {
        let mut parts: Vec<(f64, &Node)> = self
            .children
            .iter()
            .map(|child| (child.missing(catalog), child))
            .collect();
        parts.sort_by(|a, b| b.0.total_cmp(&a.0));
        let mut placed = 0.0;
        for (cost, part) in parts {
            let left = gold - placed;
            placed += if cost <= left {
                cost
            } else {
                part.placeable(catalog, left)
            };
        }
        placed
    }

    /// Every part below this node that is still to be bought.
    pub fn parts<'a>(&'a self, out: &mut Vec<&'a Node>) {
        for child in &self.children {
            if child.owned.is_none() {
                out.push(child);
                child.parts(out);
            }
        }
    }
}
