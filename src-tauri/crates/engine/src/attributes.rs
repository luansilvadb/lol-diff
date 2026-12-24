//! Reading the numbers of champions and items. A key a record lacks is NaN, as `undefined` is
//! in the TypeScript engine: it fails every comparison instead of counting as zero.

use gamedata::{Champion, GoldValue, Item, OrderedMap};

use crate::js::truthy;

fn number(map: &OrderedMap<f64>, key: &str) -> f64 {
    map.get(key).copied().unwrap_or(f64::NAN)
}

pub(crate) trait ChampionNumbers {
    fn rating(&self, key: &str) -> f64;
    fn ability_trait(&self, key: &str) -> f64;
    fn base_stat(&self, key: &str) -> f64;
}

impl ChampionNumbers for Champion {
    fn rating(&self, key: &str) -> f64 {
        number(&self.ratings, key)
    }

    fn ability_trait(&self, key: &str) -> f64 {
        number(&self.traits, key)
    }

    fn base_stat(&self, key: &str) -> f64 {
        number(&self.stats, key)
    }
}

pub(crate) trait ItemNumbers {
    fn stat(&self, key: &str) -> f64;
    /// The stat is there and not zero.
    fn gives(&self, key: &str) -> bool;
    fn flag(&self, key: &str) -> bool;
    fn value(&self, key: &str) -> f64;
    fn gold(&self, key: &str) -> f64;
}

impl ItemNumbers for Item {
    fn stat(&self, key: &str) -> f64 {
        number(&self.features.stats, key)
    }

    fn gives(&self, key: &str) -> bool {
        truthy(self.stat(key))
    }

    fn flag(&self, key: &str) -> bool {
        self.features.flags.get(key) == Some(&true)
    }

    fn value(&self, key: &str) -> f64 {
        self.features.values.as_ref().map_or(f64::NAN, |values| number(values, key))
    }

    fn gold(&self, key: &str) -> f64 {
        match self.gold.get(key) {
            Some(GoldValue::Amount(amount)) => *amount,
            Some(GoldValue::Flag(flag)) => f64::from(u8::from(*flag)),
            None => f64::NAN,
        }
    }
}
