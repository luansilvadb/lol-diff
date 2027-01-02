//! Reading the numbers of champions and items. A key a record lacks is NaN: it fails every
//! comparison instead of counting as zero.

use gamedata::{Champion, GoldValue, Item, OrderedMap};

fn number(map: &OrderedMap<f64>, key: &str) -> f64 {
    map.get(key).copied().unwrap_or(f64::NAN)
}

pub(crate) trait ChampionNumbers {
    fn ability_trait(&self, key: &str) -> f64;
    fn base_stat(&self, key: &str) -> f64;
}

impl ChampionNumbers for Champion {
    fn ability_trait(&self, key: &str) -> f64 {
        number(&self.traits, key)
    }

    fn base_stat(&self, key: &str) -> f64 {
        number(&self.stats, key)
    }
}

pub(crate) trait ItemNumbers {
    /// How much it gives of a stat, 0 when it gives none.
    fn given(&self, key: &str) -> f64;
    fn flag(&self, key: &str) -> bool;
    fn gold(&self, key: &str) -> f64;
}

impl ItemNumbers for Item {
    fn given(&self, key: &str) -> f64 {
        self.features.stats.get(key).copied().unwrap_or(0.0)
    }

    fn flag(&self, key: &str) -> bool {
        self.features.flags.get(key) == Some(&true)
    }

    fn gold(&self, key: &str) -> f64 {
        match self.gold.get(key) {
            Some(GoldValue::Amount(amount)) => *amount,
            Some(GoldValue::Flag(flag)) => f64::from(u8::from(*flag)),
            None => f64::NAN,
        }
    }
}
