use dioxus::prelude::*;

mod layout;
mod pages;
mod routes;
use routes::Route;
//static CSS: Asset = asset!("/assets/main.css");
fn main() {
    dioxus::launch(App);
}

#[component]
fn App() -> Element {
    rsx! {
        Router::<Route> {}
    }
}
