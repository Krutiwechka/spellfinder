use crate::routes::Route;

use dioxus::prelude::*;

#[component]
pub fn NotFound(route: Vec<String>) -> Element {
    let path = route.join("/");
    rsx! {
        div {
            class: "flex min-h-[60vh] flex-col justify-center items-center gap-4 px -4 text-center",
            p {class: "text-6xl sm:text-7xl uppercase break-words ", "Page /{path} not found "}
            h1 {class: "text-9xl sm:text-10xl font-bold leading-none", "404"}

            Link {
                class: "text-4xl uppercase px-3 py-2 underline underline-offset-4 focus-visible:outline-2 focus-visible:underline-offset-2 focus-visible:outline-white",
                to: Route::Home {  }, "To home"}
        }

    }
}
