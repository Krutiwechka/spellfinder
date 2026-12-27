use dioxus::{prelude::*, CapturedError};
use spells_core::{
    models::{ActionKind, RangeKind},
    SpellFilter,
};

use crate::components::filter_buttons::{OptionButton, OptionExlButton};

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
            for level in 0..=10 {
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

#[component]
pub fn TraitsPanel() -> Element {
    let traits = use_context::<Resource<Result<Vec<String>, CapturedError>>>();
    let mut filter = use_context::<Signal<SpellFilter>>();
    rsx! {
        div {
            role: "group",
            class: "flex flex-wrap gap-2",
            match &*traits.read(){
                None => rsx!{ p { "Loading..." } },

                Some(Err(e)) => rsx!{ p { "Error: {e}" } },

                Some(Ok(items)) => rsx! {
                    for trait_ in items.clone() {
                            OptionExlButton {
                                label: &trait_,
                                state: filter.read().trait_state(&trait_),
                                onclick: move |_| filter.write().toggle_trait(&trait_),
                            }
                        }
                },
            }
        }
    }
}
