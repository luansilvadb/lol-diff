//! Which items can be held together.

use super::Catalog;

impl Catalog {
    /// No group over its limit and no unique passive twice. Meant for finished items: components
    /// are used up on the way and are not judged here. A transformed item still counts as the
    /// item it came from.
    pub fn legal(&self, ids: &[u32]) -> bool {
        let mut groups: Vec<(&str, u8)> = Vec::new();
        let mut passives: Vec<&str> = Vec::new();
        for &id in ids {
            let mut own_groups: Vec<(&str, u8)> = Vec::new();
            let mut own_passives: Vec<&str> = Vec::new();
            let mut next = Some(id);
            while let Some(item) = next.and_then(|id| self.get(id)) {
                for (group, max) in &item.limits {
                    if !own_groups.iter().any(|(g, _)| g == group) {
                        own_groups.push((group, *max));
                    }
                }
                for passive in &item.passives {
                    if !own_passives.contains(&passive.as_str()) {
                        own_passives.push(passive);
                    }
                }
                next = item.source;
            }
            if own_passives.iter().any(|p| passives.contains(p)) {
                return false;
            }
            passives.extend(own_passives);
            for (group, max) in own_groups {
                let held = groups.iter().filter(|(g, _)| *g == group).count();
                if held >= usize::from(max) {
                    return false;
                }
                groups.push((group, max));
            }
        }
        true
    }
}
