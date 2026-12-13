use dioxus::prelude::*;

mod layout;
mod pages;
mod routes;
use routes::Route;
static CSS: Asset = asset!("/assets/tailwind.css");
static FAVICON: Asset = asset!("/assets/favicon.ico");
fn main() {
    dioxus::launch(App);
}

#[component]
fn App() -> Element {
    rsx! {

        document::Link { rel: "stylesheet", href: CSS }
        document::Link { rel: "icon", href: FAVICON }
        Router::<Route> {}
    }
}
