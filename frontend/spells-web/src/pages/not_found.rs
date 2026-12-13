use crate::routes::Route;

use dioxus::prelude::*;

#[component]
pub fn NotFound(route: Vec<String>) -> Element {
    let path = route.join("/");
    rsx! {
        h1 {"404"}
        p { "Page /{path} not found"}
        Link {to: Route::Home {  }, "To home"}

    }
}
