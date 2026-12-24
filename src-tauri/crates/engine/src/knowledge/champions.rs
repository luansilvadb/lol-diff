//! Looking up what a champion's class rules get wrong: the keystone it really plays, the order
//! it maxes its basic abilities in, and the class or item style where its archetypes mislead.
//! A value can depend on the role; "ANY" stands for the other roles.

use crate::{BuildClass, ItemStyle};

use super::CHAMPIONS;

#[derive(Debug)]
pub enum ByRole<T: 'static> {
    All(T),
    Per(&'static [(&'static str, T)]),
}

#[derive(Debug)]
pub struct ChampKnowledge {
    // Basic abilities in the order they are maxed ("QEW").
    pub max: Option<ByRole<&'static str>>,
    pub ks: Option<ByRole<&'static str>>,
    pub cls: Option<ByRole<BuildClass>>,
    pub style: Option<ByRole<ItemStyle>>,
}

/// Where each entry of the table starts from.
pub(super) const K: ChampKnowledge = ChampKnowledge { max: None, ks: None, cls: None, style: None };

impl ChampKnowledge {
    pub(super) const fn max(mut self, order: &'static str) -> Self {
        self.max = Some(ByRole::All(order));
        self
    }
    pub(super) const fn max_by(mut self, orders: &'static [(&'static str, &'static str)]) -> Self {
        self.max = Some(ByRole::Per(orders));
        self
    }
    pub(super) const fn ks(mut self, keystone: &'static str) -> Self {
        self.ks = Some(ByRole::All(keystone));
        self
    }
    pub(super) const fn ks_by(mut self, keystones: &'static [(&'static str, &'static str)]) -> Self {
        self.ks = Some(ByRole::Per(keystones));
        self
    }
    pub(super) const fn cls(mut self, class: BuildClass) -> Self {
        self.cls = Some(ByRole::All(class));
        self
    }
    pub(super) const fn cls_by(mut self, classes: &'static [(&'static str, BuildClass)]) -> Self {
        self.cls = Some(ByRole::Per(classes));
        self
    }
    pub(super) const fn style(mut self, style: ItemStyle) -> Self {
        self.style = Some(ByRole::All(style));
        self
    }
}

fn for_role<T: Copy>(value: Option<&ByRole<T>>, role: Option<&str>) -> Option<T> {
    match value? {
        ByRole::All(value) => Some(*value),
        ByRole::Per(map) => {
            let of = |wanted: &str| map.iter().find(|(role, _)| *role == wanted).map(|(_, value)| *value);
            role.and_then(of).or_else(|| of("ANY"))
        }
    }
}

fn knowledge(id: &str) -> Option<&'static ChampKnowledge> {
    CHAMPIONS.iter().find(|(champion, _)| *champion == id).map(|(_, known)| known)
}

pub fn known_class(id: &str, role: Option<&str>) -> Option<BuildClass> {
    for_role(knowledge(id)?.cls.as_ref(), role)
}

pub fn known_style(id: &str, role: Option<&str>) -> Option<ItemStyle> {
    for_role(knowledge(id)?.style.as_ref(), role)
}

pub fn known_keystone(id: &str, role: Option<&str>) -> Option<&'static str> {
    for_role(knowledge(id)?.ks.as_ref(), role)
}

pub fn known_max_order(id: &str, role: Option<&str>) -> Option<&'static str> {
    for_role(knowledge(id)?.max.as_ref(), role)
}
