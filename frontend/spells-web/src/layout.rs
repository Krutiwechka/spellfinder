use dioxus::prelude::*;

use crate::routes::Route;
#[component]
pub fn Layout() -> Element {
    rsx! {
        div{
            class: "flex flex-col min-h-dvh",
            header {
                Link {to: Route::Home {}, "PF2e Spells"}
                Link {to: Route::About {}, "About project"}
                hr { class: "bg--stone--100" }
            }
            main {
                class: "flex-1",
                Outlet::<Route> {}
            }
            footer {
                hr { class: "bg--stone--100" }
                "@Krutiwechka"
            }
        }
    }
}
