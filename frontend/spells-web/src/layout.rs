use crate::routes::Route;
use dioxus::prelude::*;
use spells_core::{ApiClient, SpellFilter};
#[component]
pub fn Layout() -> Element {
    let base_url = option_env!("API_BASE_URL").unwrap_or("http://localhost:4010");
    use_context_provider(|| ApiClient::build(base_url));
    let api = use_context::<ApiClient>();
    let spells = use_resource(move || {
        let api = api.clone();
        async move {
            let items = api.list_spells().await.context("Failed to load spells")?;
            dioxus::Ok(items)
        }
    });

    let api = use_context::<ApiClient>();
    let traits = use_resource(move || {
        let api = api.clone();
        async move {
            let items = api.list_traits().await.context("Failed to load traits")?;
            dioxus::Ok(items)
        }
    });
    use_context_provider(|| spells);
    use_context_provider(|| Signal::new(SpellFilter::default()));
    use_context_provider(|| traits);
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
