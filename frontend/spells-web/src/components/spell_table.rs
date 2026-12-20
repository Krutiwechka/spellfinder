use dioxus::prelude::*;

use crate::routes::Route;

#[component]
pub fn SpellTable() -> Element {
    rsx! {
        table { class: "w-full table-fixed",
            caption { class: "sr-only", "Spell list" }
            thead {
                tr { class: "border-b-2 border-white",
                    th { scope: "col", class: "md:w-96 px-2 py-2 text-left text-lg font-normal md:text-2xl", "Name" }
                    th { scope: "col", class: "w-16 px-2 py-2 text-left text-lg font-normal md:w-24 md:text-2xl", "Level" }
                    th { scope: "col", class: "w-20 px-2 py-2 text-left text-lg font-normal md:w-32 md:text-2xl", "Actions" }
                    th { scope: "col", class: "px-2 py-2 text-left text-lg font-normal md:text-2xl", "Traits" }
                }
            }
            tbody {
                tr { class: "border-b border-white/10 hover:bg-white/5",
                    td { class: "p-0",
                        Link {
                            class: "block break-words px-2 py-2 text-lg underline underline-offset-4 md:text-2xl",
                            to: Route::SpellPage { id: "fireball".to_string() },
                            "Fireball"
                        }
                    }
                    td { class: "px-2 py-2 text-lg md:text-2xl", "2" }
                    td { class: "px-2 py-2 text-lg md:text-2xl", "3" }
                    td { class: "truncate px-2 py-2 text-base text-neutral-400 md:text-lg", title: "Some traits", "Some traits" }
                }
            }
        }
    }
}
