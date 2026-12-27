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
                //FilterButton {label: "Level"}
                FilterButton {label: "Actions", is_active: filter.read().is_actions_active(), is_expanded: open() == Some(FilterKind::Actions), onclick: move |_| toggle_panel(FilterKind::Actions)}
                //FilterButton {label: "Range"}
                //FilterButton {label: "Trait"}
                button {
                    class: "inline-flex size-10 cursor-pointer items-center justify-center border-2 border-white text-2xl leading-none hover:bg-white/10 focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-white",
                    "+"
                }
            }

        }
    }
}

#[component]
pub fn FilterButton(
    label: String,
    is_active: bool,
    is_expanded: bool,
    onclick: EventHandler<()>,
) -> Element {
    let look = if is_active {
        "bg-white text-neutral-900 hover:bg-white/90"
    } else {
        "hover:bg-white/10"
    };
    let ring = if is_expanded {
        "ring-1 ring-white ring-offset-2 outline-offset-neutral-900"
    } else {
        ""
    };
    rsx! {
        button {
            class: "min-w-28 cursor-pointer whitespace-nowrap border-2 border-white px-4 py-1 text-lg focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-white {look} {ring}",
            onclick: move |_| onclick.call(()),
            "{label}"
        }
    }
}
