use crate::routes::Route;
use dioxus::prelude::*;
#[component]
pub fn SpellPage(id: String) -> Element {
    rsx! {
        Link{ to: Route::Home{}, "Back to list" }
        h1 { "Spell: {id}" }
    }
}
