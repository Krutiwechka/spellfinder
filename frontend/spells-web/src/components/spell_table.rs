use crate::routes::Route;
use dioxus::{prelude::*, CapturedError};
use spells_core::{SpellFilter, SpellSummary};

#[component]
pub fn SpellTable() -> Element {
    rsx! {
        table { class: "w-full table-fixed",
            caption { class: "sr-only", "Spell list" }
            thead {
                tr { class: "border-b-2 border-white",
                    th { scope: "col", class: "md:w-96 px-2 py-2 text-left text-lg font-normal md:text-2xl", "Name" }
                    th { scope: "col", class: "w-16 px-2 py-2 text-left text-lg font-normal md:w-24 md:text-2xl", "Level" }
                    th { scope: "col", class: "w-20 md:w-32 px-2 py-2 text-left text-lg font-normal md:w-32 md:text-2xl", "Actions" }
                    th { scope: "col", class: "hidden md:table-cell w-32 px-2 py-2 text-left text-lg font-normal md:w-32 md:text-2xl", "Range" }
                    th { scope: "col", class: "hidden md:table-cell px-2 py-2 text-left text-lg font-normal md:text-2xl", "Traits" }
                }
            }
            Body {}

        }
    }
}

#[component]
fn Body() -> Element {
    let spells = use_context::<Resource<Result<Vec<SpellSummary>, CapturedError>>>();
    let filter = use_context::<Signal<SpellFilter>>();
    rsx! {
        tbody {
            match &*spells.read() {
                None => rsx! {
                    tr { class: "border-b border-white/10 hover:bg-white/5",
                        td { class: "px-2 py-2 text-lg md:text-2xl", "Loading..." }
                    }
                },
                Some(Err(e)) => rsx! {
                    tr { class: "border-b border-white/10 hover:bg-white/5",
                        td { class: "px-2 py-2 text-lg md:text-2xl", "Error: {e}" }
                    }
                },
                Some(Ok(items)) => rsx! {
                    for spell in filter.read().apply(items) {
                        tr { class: "border-b border-white/10 hover:bg-white/5",
                            td { class: "p-0",
                                Link {
                                    class: "block break-words px-2 py-2 text-lg underline underline-offset-4 md:text-2xl",
                                    to: Route::SpellPage { id: spell.id.clone() },
                                    "{spell.name}"
                                }
                            }
                            td { class: "px-2 py-2 text-lg md:text-2xl", "{spell.level}" }
                            td { class: "px-2 py-2 text-lg md:text-2xl", "{spell.actions}" }
                            td { class: "hidden md:table-cell px-2 py-2 text-lg md:text-2xl", "{spell.range}" }
                            td { class: "hidden md:table-cell truncate px-2 py-2 text-base text-neutral-400 md:text-lg", "{spell.traits.join(\", \")}" }
                        }
                    }
                },
            }
        }
    }
}
