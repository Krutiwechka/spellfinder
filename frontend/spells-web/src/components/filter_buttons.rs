use dioxus::prelude::*;
use spells_core::filter::OptionState;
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
        "ring-1 ring-white ring-offset-2 ring-offset-neutral-900"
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

#[component]
pub fn OptionButton(label: String, is_selected: bool, onclick: EventHandler<()>) -> Element {
    let look = if is_selected {
        "bg-white text-neutral-900 hover:bg-white/90"
    } else {
        "hover:bg-white/10"
    };
    rsx! {
        button {
            class: "cursor-pointer whitespace-nowrap border-2 border-white px-3 py-1 text-base focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-white {look}",
            onclick: move |_| onclick.call(()),
            "{label}"
        }
    }
}

#[component]
pub fn OptionExlButton(
    label: String,
    state: Option<OptionState>,
    onclick: EventHandler<()>,
) -> Element {
    let look = match state {
        Some(OptionState::Included) => "bg-white text-neutral-900 hover:bg-white/90",
        Some(OptionState::Excluded) => {
            "bg-white text-neutral-900 hover:bg-white/90 line-through decoration-3"
        }
        None => "hover:bg-white/10",
    };
    rsx! {
        button {
            class: "cursor-pointer whitespace-nowrap border-2 border-white px-3 py-1 text-base focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-white {look}",
            onclick: move |_| onclick.call(()),
            "{label}"
        }
    }
}
