use dioxus::prelude::*;

use crate::routes::Route;

#[component]
pub fn Header() -> Element {
    rsx! {
        header {
            class: "sticky top-0 z-10 bg-neutral-900 border-b-2 border-white",
            div {
                class: "flex flex-col gap-3 lg:flex-row lg:items-center lg:gap-6 px-3 py-2",
                div {
                    class: "mx-auto flex w-fit max-w-full gap-1 overflow-x-auto lg:mx-0 lg:w-auto lg:flex-1",
                    role: "group", "aria-label": "Tradition",
                    button {class: "cursor-pointer font-bold whitespace-nowrap px-2 py-1 text-base uppercase hover:bg-white/10 focus-visible:outline-2 focus-visible:outline-white", "All"}
                    button {class: "cursor-pointer font-bold whitespace-nowrap px-2 py-1 text-base uppercase hover:bg-white/10 focus-visible:outline-2 focus-visible:outline-white", "Arcane"}
                    button {class: "cursor-pointer font-bold whitespace-nowrap px-2 py-1 text-base uppercase hover:bg-white/10 focus-visible:outline-2 focus-visible:outline-white", "Divine"}
                    button {class: "cursor-pointer font-bold whitespace-nowrap px-2 py-1 text-base uppercase hover:bg-white/10 focus-visible:outline-2 focus-visible:outline-white", "Occult"}
                    button {class: "cursor-pointer font-bold whitespace-nowrap px-2 py-1 text-base uppercase hover:bg-white/10 focus-visible:outline-2 focus-visible:outline-white", "Primal"}
                }
                input {
                    class: "min-w-0  lg:w-[40vw] lg:max-w-3xl focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-white placeholder:text-neutral-500 lg:max-w-3xl text-center px-3 py-1.5 bg-neutral-100 text-neutral-900",

                    r#type: "search",
                    "aria-label": "Search spells",
                    placeholder: "Search",
                }
                Link {class: "hidden lg:block shrink-0 whitespace-nowrap text-4xl font-bold uppercase leading-none tracking-wide lg:flex-1 lg:text-right", to: Route::Home {}, "Spellfinder"}

            }
        }
    }
}
