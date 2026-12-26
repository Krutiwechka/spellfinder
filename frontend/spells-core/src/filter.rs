use crate::{models::Tradition, SpellSummary};

#[derive(Debug, Eq, PartialEq, Clone, Default)]
pub struct SpellFilter {
    pub query: String,
    pub traditions: Vec<Tradition>,
}

impl SpellFilter {
    pub fn apply<'a>(&self, spells: &'a [SpellSummary]) -> Vec<&'a SpellSummary> {
        spells.iter().filter(|&s| self.matches(s)).collect()
    }
    pub fn matches(&self, spell: &SpellSummary) -> bool {
        self.matches_query(spell) && self.matches_traditions(spell)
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
    pub fn toggle_tradition(&mut self, trad: Tradition) {
        if let Some(pos) = self.traditions.iter().position(|&t| t == trad) {
            self.traditions.remove(pos);
        } else {
            self.traditions.push(trad);
        }
    }
}
