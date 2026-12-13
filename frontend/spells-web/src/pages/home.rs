use crate::routes::Route;
use dioxus::prelude::*;
#[component]
pub fn Home() -> Element {
    rsx! {
        h1 {"Spelllist"}
        Link{ to: Route::SpellPage { id: "fireball".to_string()}, "Fireball" }

    }
}
