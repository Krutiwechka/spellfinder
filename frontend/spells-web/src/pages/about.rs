use crate::routes::Route;
use dioxus::prelude::*;
#[component]
pub fn About() -> Element {
    rsx! {
        "Spellfinder - fast spell finder"
        Link{ to: Route::Home{}, "To list" }
    }
}
