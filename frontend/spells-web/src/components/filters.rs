use crate::components::filter_buttons::{FilterButton, OptionButton};
use dioxus::prelude::*;
use spells_core::models::ActionKind;
use spells_core::SpellFilter;
#[derive(Clone, Copy, PartialEq)]
enum FilterKind {
    Level,
    Actions,
    Range,
    Traits,
    More,
}

#[component]
pub fn Filters() -> Element {
    let mut open = use_signal(|| None::<FilterKind>);
    let mut filter = use_context::<Signal<SpellFilter>>();
    let mut toggle_panel = move |kind: FilterKind| {
        if open() == Some(kind) {
            open.set(None);
        } else {
            open.set(Some(kind));
        }
    };
    rsx! {
        section {
            class: "flex flex-col gap-3",
            "aria-labelledby": "filters-heading",
            h2 {
                id: "filters-heading",
                class: "text-3xl",
                "Filters"
            }
            div {
                class: "flex flex-wrap items-center gap-x-3 gap-y-2",
                FilterButton {label: "Level", is_active: filter.read().is_level_active(), is_expanded: open() == Some(FilterKind::Level), onclick: move |_| toggle_panel(FilterKind::Level)}
                FilterButton {label: "Actions", is_active: filter.read().is_actions_active(), is_expanded: open() == Some(FilterKind::Actions), onclick: move |_| toggle_panel(FilterKind::Actions)}
                //FilterButton {label: "Range"}
                //FilterButton {label: "Trait"}
                button {
                    class: "inline-flex size-10 cursor-pointer items-center justify-center border-2 border-white text-2xl leading-none hover:bg-white/10 focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-white",
                    "+"
                }
            }
            if let Some(kind) = open() {
                div {
                    class: "border-2 border-white p-4",
                    match kind {
                        FilterKind::Actions => rsx! {ActionsPanel{}},
                        FilterKind::Level => rsx! {LevelPanel{}},
                        _ => rsx! {}
                    }
                }
            }

        }
    }
}

#[component]
fn ActionsPanel() -> Element {
    let mut filter = use_context::<Signal<SpellFilter>>();
    rsx! {
        div {
            role: "group",
            class: "flex flex-wrap gap-2",
            for kind in ActionKind::ALL {
                OptionButton {
                    label: kind.to_string(),
                    is_selected: filter.read().actions.contains(&kind),
                    onclick: move |_| filter.write().toggle_actions(kind),
                }
            }
        }
    }
}

#[component]
fn LevelPanel() -> Element {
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
