//! Cases drawn from a seed, the same on every run.

use std::collections::BTreeMap;

use advisor::{Catalog, Held, Scene};

use super::{basic_boots, boots, catalog, item, By};

/// A small deterministic generator for drawn cases.
pub struct Draw(pub u64);

impl Draw {
    pub fn next(&mut self) -> f64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 >> 11) as f64 / (1u64 << 53) as f64
    }

    pub fn between(&mut self, low: f64, high: f64) -> f64 {
        low + (high - low) * self.next()
    }
}

/// Six items with drawn prices, two pairs of boots and a judge with synergy and diminishing
/// returns, so that the order matters in more than one way.
pub fn drawn(seed: u64) -> (Catalog, By<impl Fn(&Held, Scene, f64) -> f64 + Sync>) {
    let mut draw = Draw(seed.wrapping_mul(2_654_435_761) | 1);
    let mut sheets = vec![basic_boots(), boots(3001), boots(3002)];
    let mut flat = BTreeMap::new();
    let mut share = BTreeMap::new();
    for id in 1..=6u32 {
        let price = 2000 + (draw.between(0.0, 14.0) as u32) * 100;
        sheets.push(item(id, price));
        let multiplies = draw.next() < 0.3;
        let strength = f64::from(price) / 3000.0 * draw.between(0.6, 1.4);
        flat.insert(id, if multiplies { 1.0 } else { 8.0 * strength });
        share.insert(id, if multiplies { 0.35 * strength } else { 0.0 });
    }
    for id in [3001u32, 3002] {
        flat.insert(id, draw.between(0.5, 3.0));
    }
    let lane_taste = draw.between(0.5, 1.5);
    let judge = By(move |held: &Held, scene: Scene, _| {
        let ids = held.items().iter().map(|i| i.id);
        let base: f64 = 4.0 + ids.clone().filter_map(|id| flat.get(&id)).sum::<f64>();
        let more: f64 = ids.filter_map(|id| share.get(&id)).sum();
        let taste = if scene == Scene::Lane {
            lane_taste
        } else {
            1.0
        };
        taste * (base * (1.0 + more)).powf(0.85)
    });
    (catalog(sheets), judge)
}
