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

#[derive(PartialEq, Eq, Debug, Clone, Copy, Serialize, Deserialize)]
pub struct Action {
    pub kind: ActionKind,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub minutes: Option<u32>,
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

#[derive(PartialEq, Eq, Debug, Clone, Serialize, Deserialize)]
pub struct Range {
    pub kind: RangeKind,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub feet: Option<u32>,
}

#[derive(PartialEq, Eq, Debug, Clone, Copy, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Tradition {
    Arcane,
    Divine,
    Occult,
    Primal,
}

#[derive(PartialEq, Eq, Debug, Clone, Serialize, Deserialize)]
pub struct SpellSummary {
    id: String,
    name: String,
    level: u8,
    actions: Action,
    renge: Range,
    traditions: Vec<Tradition>,
    traits: Vec<String>,
}
