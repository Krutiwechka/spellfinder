use dioxus::prelude::*;

use crate::routes::Route;

#[component]
pub fn Filters() -> Element {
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
                button {
                    class: "min-w-28 cursor-pointer whitespace-nowrap border-2 border-white px-4 py-1 text-lg hover:bg-white/10 focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-white",
                    "Level"
                }
                button {
                    class: "min-w-28 cursor-pointer whitespace-nowrap border-2 border-white px-4 py-1 text-lg hover:bg-white/10 focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-white",
                    "Actions"
                }
                button {
                    class: "min-w-28 cursor-pointer whitespace-nowrap border-2 border-white px-4 py-1 text-lg hover:bg-white/10 focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-white",
                    "Range"
                }
                button {
                    class: "min-w-28 cursor-pointer whitespace-nowrap border-2 border-white px-4 py-1 text-lg hover:bg-white/10 focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-white",
                    "Trait"
                }
                button {

                    class: "inline-flex size-10 cursor-pointer items-center justify-center border-2 border-white text-2xl leading-none hover:bg-white/10 focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-white",
                    "+"
                }
            }

        }
    }
}
