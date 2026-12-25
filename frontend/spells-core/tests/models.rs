use serde::{de::DeserializeOwned, Serialize};
use spells_core::models::{Health, Spells, Traits};
fn assert_goldenfile<T: DeserializeOwned + Serialize>(raw: &str) {
    let original: serde_json::Value = serde_json::from_str(raw).unwrap();
    let parsed: T = serde_json::from_str(raw).unwrap();
    assert_eq!(serde_json::to_value(&parsed).unwrap(), original);
}

#[test]
fn spell_list_example_matches_model() {
    assert_goldenfile::<Spells>(include_str!("../../../contract/examples/spells.json"));
}
#[test]
fn trait_list_example_matches_model() {
    assert_goldenfile::<Traits>(include_str!("../../../contract/examples/traits.json"));
}
#[test]
fn health_example_matches_model() {
    assert_goldenfile::<Health>(include_str!("../../../contract/examples/health.json"));
}
