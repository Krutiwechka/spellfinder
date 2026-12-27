use dioxus::prelude::*;
use spells_core::{
    models::{ActionKind, RangeKind},
    SpellFilter,
};

use crate::components::filter_buttons::OptionButton;

#[component]
pub fn ActionsPanel() -> Element {
    let mut filter = use_context::<Signal<SpellFilter>>();
    rsx! {
        div {
            role: "group",
            class: "flex flex-wrap gap-2",
            for kind in ActionKind::ALL {
                OptionButton{
                    label: kind.to_string(),
                    is_selected: filter.read().actions.contains(&kind),
                    onclick: move |_| filter.write().toggle_actions(kind),
                }
            }
        }
    }
}

#[component]
pub fn LevelPanel() -> Element {
    let mut filter = use_context::<Signal<SpellFilter>>();
    rsx! {
        div {
            role: "group",
            class: "flex flex-wrap gap-2",
            for level in 0..=9 {
                OptionButton {
                    label: level,
                    is_selected: filter.read().level.contains(&level),
                    onclick: move |_| filter.write().toggle_level(level),
                }
            }
        }
    }
}

#[component]
pub fn RangePanel() -> Element {
    let mut filter = use_context::<Signal<SpellFilter>>();
    rsx! {
        div {
            role: "group",
            class: "flex flex-wrap gap-2",
            for kind in RangeKind::ALL {
                OptionButton{
                    label: kind.to_string(),
                    is_selected: filter.read().range.contains(&kind),
                    onclick: move |_| filter.write().toggle_range(kind),
                }
            }
        }
    }
}
