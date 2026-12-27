use crate::components::{Filters, SpellTable};
use dioxus::prelude::*;
#[component]
pub fn Home() -> Element {
    rsx! {
        div {
            class: "flex flex-col gap-6",
            h1 {class: "sr-only", "Home page"}
            Filters{ }
            SpellTable {  }
        }
    }
}
