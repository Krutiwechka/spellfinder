use spells_core::{
    models::{Action, ActionKind, Tradition},
    SpellFilter, SpellSummary, Spells,
};
fn spells() -> Vec<SpellSummary> {
    serde_json::from_str::<Spells>(include_str!("../../../contract/examples/spells.json"))
        .unwrap()
        .items
}

fn ids<'a>(found: &[&'a SpellSummary]) -> Vec<&'a str> {
    found.iter().map(|s| s.id.as_str()).collect()
}
#[test]
fn empty_filter_returns_everything() {
    let all = spells();
    assert_eq!(SpellFilter::default().apply(&all).len(), spells().len())
}

#[test]
fn query_test() {
    let all = spells();
    let filter = SpellFilter {
        query: "  fIRE    ".to_string(),
        ..Default::default()
    };
    assert_eq!(ids(&filter.apply(&all)), ["fireball"])
}

#[test]
fn traditions_test() {
    let all = spells();
    let mut filter = SpellFilter::default();
    filter.toggle_tradition(Tradition::Primal);
    filter.toggle_tradition(Tradition::Divine);
    filter.toggle_tradition(Tradition::Arcane);
    filter.toggle_tradition(Tradition::Arcane);
    assert_eq!(
        ids(&filter.apply(&all)),
        ["dream-message", "fireball", "heal"]
    )
}

#[test]
fn actions_test() {
    let all = spells();
    let mut filter = SpellFilter::default();
    filter.toogle_actions(Action {
        kind: ActionKind::Two,
        minutes: None,
    });
    filter.toogle_actions(Action {
        kind: ActionKind::Variable,
        minutes: None,
    });
    filter.toogle_actions(Action {
        kind: ActionKind::Variable,
        minutes: None,
    });
    assert_eq!(
        ids(&filter.apply(&all)),
        ["fireball", "telekinetic-projectile"]
    )
}
