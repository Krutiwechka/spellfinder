use dioxus::prelude::*;

mod components;
mod layout;
mod pages;
mod routes;
use routes::Route;
static CSS: Asset = asset!("/assets/tailwind.css");
static FAVICON: Asset = asset!("/assets/pics/favicon.ico");
static FONT_REGULAR: Asset = asset!("/assets/fonts/IosevkaCharon-Regular.woff2");
static FONT_BOLD: Asset = asset!("/assets/fonts/IosevkaCharon-Bold.woff2");

fn main() {
    dioxus::launch(App);
}

#[component]
fn App() -> Element {
    let regular = format!("@font-face {{ font-family: 'Iosevka Charon'; font-weight: 400; font-display: swap; src: url('{FONT_REGULAR}') format('woff2'); }}");
    let bold = format!("@font-face {{ font-family: 'Iosevka Charon'; font-weight: 700; font-display: swap; src: url('{FONT_BOLD}') format('woff2'); }}");

    rsx! {

        document::Link { rel: "stylesheet", href: CSS }
        document::Link { rel: "icon", href: FAVICON }
        document::Style {"{regular}{bold}" }
        Router::<Route> {}
    }
}
