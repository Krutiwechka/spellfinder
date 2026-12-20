use crate::routes::Route;
use dioxus::prelude::*;
#[component]
pub fn Layout() -> Element {
    rsx! {
        div{
            class: "flex flex-col min-h-dvh",
            crate::components::Header {  }
            main {
                class: "flex-1 px-3 py-4",
                Outlet::<Route> {}
            }
            footer {
                hr { class: "bg--stone--100" }
                "@Krutiwechka"
            }
        }
    }
}
