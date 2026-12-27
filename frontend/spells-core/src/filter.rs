use crate::{
    models::{Action, ActionKind, Tradition},
    SpellSummary,
};

#[derive(Debug, Eq, PartialEq, Clone, Default)]
pub struct SpellFilter {
    pub query: String,
    pub traditions: Vec<Tradition>,
    pub actions: Vec<ActionKind>,
}

impl SpellFilter {
    pub fn apply<'a>(&self, spells: &'a [SpellSummary]) -> Vec<&'a SpellSummary> {
        spells.iter().filter(|&s| self.matches(s)).collect()
    }
    pub fn matches(&self, spell: &SpellSummary) -> bool {
        self.matches_query(spell) && self.matches_traditions(spell) && self.matches_actions(spell)
    }

    fn matches_traditions(&self, spell: &SpellSummary) -> bool {
        if self.traditions.is_empty() {
            return true;
        }
        spell
            .traditions
            .iter()
            .any(|tr| self.traditions.contains(tr))
    }
    fn matches_query(&self, spell: &SpellSummary) -> bool {
        let q = self.query.trim();
        if q.is_empty() {
            return true;
        }
        spell.name.to_lowercase().contains(&q.to_lowercase())
    }
    fn matches_actions(&self, spell: &SpellSummary) -> bool {
        if self.actions.is_empty() {
            return true;
        }
        self.actions.contains(&spell.actions.kind)
    }
    pub fn toggle_tradition(&mut self, trad: Tradition) {
        if let Some(pos) = self.traditions.iter().position(|&t| t == trad) {
            self.traditions.remove(pos);
        } else {
            self.traditions.push(trad);
        }
    }

    pub fn toogle_actions(&mut self, act: Action) {
        if let Some(pos) = self.actions.iter().position(|&a| a == act.kind) {
            self.actions.remove(pos);
        } else {
            self.actions.push(act.kind);
        }
    }
    pub fn is_traditions_active(&self) -> bool {
        !self.traditions.is_empty()
    }
    pub fn is_actions_active(&self) -> bool {
        !self.actions.is_empty()
    }
}
