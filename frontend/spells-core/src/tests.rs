use super::models::{Health, Spells, Traits};
use serde_json::{json, Value};
#[test]
fn spell_list_example_matches_model() {
    let raw = include_str!("../../../contract/examples/spells.json");
    let original: serde_json::Value = serde_json::from_str(raw).unwrap();
    let parsed: Spells = serde_json::from_str(raw).unwrap();
    let value = serde_json::to_value(&parsed).unwrap();
    assert_eq!(value, original);
}
#[test]
fn trait_list_example_matches_model() {
    let raw = include_str!("../../../contract/examples/traits.json");
    let original: serde_json::Value = serde_json::from_str(raw).unwrap();
    let parsed: Traits = serde_json::from_str(raw).unwrap();
    let value = serde_json::to_value(&parsed).unwrap();
    assert_eq!(value, original);
}
#[test]
fn health_example_matches_model() {
    let raw = include_str!("../../../contract/examples/health.json");
    let original: serde_json::Value = serde_json::from_str(raw).unwrap();
    let parsed: Health = serde_json::from_str(raw).unwrap();
    let value = serde_json::to_value(&parsed).unwrap();
    assert_eq!(value, original);
}
