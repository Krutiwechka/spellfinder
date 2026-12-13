use dioxus::prelude::*;

use crate::routes::Route;

#[component]
pub fn Layout() -> Element {
    rsx! {
        header {
            Link {to: Route::Home {  }, "PF2e Spells"}
            Link {to: Route::About {}, "About project"}
        }
        main {
            Outlet::<Route> {}
        }
        footer {
            "@Krutiwechka"
        }
    }
}
