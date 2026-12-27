use std::fmt;

use serde::{Deserialize, Serialize};

#[derive(PartialEq, Eq, Debug, Clone, Copy, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ActionKind {
    Free,
    Reaction,
    One,
    Two,
    Three,
    Variable,
    Long,
}
impl ActionKind {
    pub const ALL: [ActionKind; 7] = [
        ActionKind::One,
        ActionKind::Two,
        ActionKind::Three,
        ActionKind::Variable,
        ActionKind::Reaction,
        ActionKind::Free,
        ActionKind::Long,
    ];
}
impl fmt::Display for ActionKind {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            ActionKind::Free => write!(f, "Free"),
            ActionKind::Reaction => write!(f, "Reaction"),
            ActionKind::One => write!(f, "1"),
            ActionKind::Two => write!(f, "2"),
            ActionKind::Three => write!(f, "3"),
            ActionKind::Variable => write!(f, "Variable"),
            ActionKind::Long => write!(f, "Long"),
        }
    }
}
#[derive(PartialEq, Eq, Debug, Clone, Copy, Serialize, Deserialize)]
pub struct Action {
    pub kind: ActionKind,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub minutes: Option<u32>,
}
impl fmt::Display for Action {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self.kind {
            ActionKind::Free => write!(f, "◇"),
            ActionKind::Reaction => write!(f, "↩"),
            ActionKind::One => write!(f, "◆"),
            ActionKind::Two => write!(f, "◆◆"),
            ActionKind::Three => write!(f, "◆◆◆"),
            ActionKind::Variable => write!(f, "Variable"),
            ActionKind::Long => write!(f, "{} mins", self.minutes.expect("Mins option")),
        }
    }
}

#[derive(PartialEq, Eq, Debug, Clone, Copy, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RangeKind {
    #[serde(rename = "self")]
    Self_,
    Touch,
    Feet,
    Other,
}
impl RangeKind {
    pub const ALL: [RangeKind; 4] = [
        RangeKind::Self_,
        RangeKind::Touch,
        RangeKind::Other,
        RangeKind::Feet,
    ];
}
impl fmt::Display for RangeKind {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            RangeKind::Self_ => write!(f, "Self"),
            RangeKind::Touch => write!(f, "Touch"),
            RangeKind::Feet => write!(f, "Distant"),
            RangeKind::Other => write!(f, "Other"),
        }
    }
}
#[derive(PartialEq, Eq, Debug, Clone, Serialize, Deserialize)]
pub struct Range {
    pub kind: RangeKind,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub feet: Option<u32>,
}
impl fmt::Display for Range {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self.kind {
            RangeKind::Self_ => write!(f, "Self"),
            RangeKind::Touch => write!(f, "Touch"),
            RangeKind::Other => write!(f, "Other"),
            RangeKind::Feet => write!(f, "{} feet", self.feet.expect("Feet option")),
        }
    }
}
#[derive(PartialEq, Eq, Debug, Clone, Copy, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Tradition {
    Arcane,
    Divine,
    Occult,
    Primal,
}
impl Tradition {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Arcane => "Arcane",
            Self::Divine => "Divine",
            Self::Occult => "Occult",
            Self::Primal => "Primal",
        }
    }
}
impl fmt::Display for Tradition {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{}", self.as_str())
    }
}
#[derive(PartialEq, Eq, Debug, Clone, Serialize, Deserialize)]
pub struct SpellSummary {
    pub id: String,
    pub name: String,
    pub level: u8,
    pub actions: Action,
    pub range: Range,
    pub traditions: Vec<Tradition>,
    pub traits: Vec<String>,
}

#[derive(PartialEq, Eq, Debug, Clone, Serialize, Deserialize)]
pub struct Health {
    pub status: String,
}

#[derive(PartialEq, Eq, Debug, Clone, Serialize, Deserialize)]
pub struct Traits {
    pub items: Vec<String>,
}

#[derive(PartialEq, Eq, Debug, Clone, Serialize, Deserialize)]
pub struct Spells {
    pub items: Vec<SpellSummary>,
}
