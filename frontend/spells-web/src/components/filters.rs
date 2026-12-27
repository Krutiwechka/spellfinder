use crate::components::filter_buttons::FilterButton;
use crate::components::filter_panels::*;
use dioxus::prelude::*;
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
    let filter = use_context::<Signal<SpellFilter>>();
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
                FilterButton {label: "Range", is_active: filter.read().is_range_active(), is_expanded: open() == Some(FilterKind::Range), onclick: move |_| toggle_panel(FilterKind::Range)}
                FilterButton {label: "Traits", is_active: filter.read().is_traits_active(), is_expanded: open() == Some(FilterKind::Traits), onclick: move |_| toggle_panel(FilterKind::Traits)}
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
                        FilterKind::Range => rsx! {RangePanel{}},
                        FilterKind::Traits => rsx! {TraitsPanel{}},
                        _ => rsx! {}
                    }
                }
            }

        }
    }
}
