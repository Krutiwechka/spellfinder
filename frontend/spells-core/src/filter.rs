use crate::{
    models::{ActionKind, RangeKind, Tradition},
    SpellSummary,
};

#[derive(Debug, Eq, PartialEq, Clone, Default)]
pub struct SpellFilter {
    pub query: String,
    pub traditions: Vec<Tradition>,
    pub actions: Vec<ActionKind>,
    pub level: Vec<u8>,
    pub range: Vec<RangeKind>,
    pub traits: Vec<Trait>,
}

impl SpellFilter {
    pub fn apply<'a>(&self, spells: &'a [SpellSummary]) -> Vec<&'a SpellSummary> {
        spells.iter().filter(|&s| self.matches(s)).collect()
    }
    pub fn matches(&self, spell: &SpellSummary) -> bool {
        self.matches_query(spell)
            && self.matches_traditions(spell)
            && self.matches_actions(spell)
            && self.matches_level(spell)
            && self.matches_range(spell)
            && self.matches_traits(spell)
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
    fn matches_level(&self, spell: &SpellSummary) -> bool {
        if self.level.is_empty() {
            return true;
        }
        self.level.contains(&spell.level)
    }
    fn matches_range(&self, spell: &SpellSummary) -> bool {
        if self.range.is_empty() {
            return true;
        }
        self.range.contains(&spell.range.kind)
    }
    fn matches_traits(&self, spells: &SpellSummary) -> bool {
        if self.traits.is_empty() {
            return true;
        }
        if self
            .traits
            .iter()
            .filter(|t| t.state == OptionState::Excluded)
            .any(|t| spells.traits.contains(&t.trait_))
        {
            return false;
        }

        if !self.traits.iter().any(|t| t.state == OptionState::Included) {
            true
        } else {
            self.traits
                .iter()
                .filter(|t| t.state == OptionState::Included)
                .all(|t| spells.traits.contains(&t.trait_))
        }
    }
    pub fn toggle_tradition(&mut self, trad: Tradition) {
        if let Some(pos) = self.traditions.iter().position(|&t| t == trad) {
            self.traditions.remove(pos);
        } else {
            self.traditions.push(trad);
        }
    }
    pub fn toggle_actions(&mut self, act: ActionKind) {
        if let Some(pos) = self.actions.iter().position(|&a| a == act) {
            self.actions.remove(pos);
        } else {
            self.actions.push(act);
        }
    }
    pub fn toggle_level(&mut self, level: u8) {
        if let Some(pos) = self.level.iter().position(|&l| l == level) {
            self.level.remove(pos);
        } else {
            self.level.push(level);
        }
    }
    pub fn toggle_range(&mut self, range: RangeKind) {
        if let Some(pos) = self.range.iter().position(|&r| r == range) {
            self.range.remove(pos);
        } else {
            self.range.push(range);
        }
    }
    pub fn toggle_trait(&mut self, trait_: &String) {
        if let Some(pos) = self.traits.iter().position(|t| t.trait_ == *trait_) {
            if self.traits.get(pos).expect("Valid position").state == OptionState::Excluded {
                self.traits.remove(pos);
            } else {
                self.traits[pos].state = OptionState::Excluded;
            }
        } else {
            self.traits.push(Trait {
                trait_: trait_.clone(),
                state: OptionState::Included,
            });
        }
    }
    pub fn trait_state(&self, trait_: &String) -> Option<OptionState> {
        self.traits
            .iter()
            .find(|t| t.trait_ == *trait_)
            .map(|t| t.state)
    }
    pub fn is_traditions_active(&self) -> bool {
        !self.traditions.is_empty()
    }
    pub fn is_actions_active(&self) -> bool {
        !self.actions.is_empty()
    }
    pub fn is_level_active(&self) -> bool {
        !self.level.is_empty()
    }
    pub fn is_range_active(&self) -> bool {
        !self.range.is_empty()
    }
    pub fn is_traits_active(&self) -> bool {
        !self.traits.is_empty()
    }
}
#[derive(Debug, Eq, PartialEq, Clone)]
pub struct Trait {
    trait_: String,
    state: OptionState,
}

#[derive(Debug, Eq, PartialEq, Clone, Copy)]
pub enum OptionState {
    Included,
    Excluded,
}
