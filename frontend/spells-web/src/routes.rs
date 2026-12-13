use dioxus::prelude::*;

use crate::layout::Layout;
use crate::pages::{About, Home, NotFound, SpellPage};

#[derive(Clone, PartialEq, Routable)]
#[rustfmt::skip]
pub enum Route {
    #[layout(Layout)]
    #[route("/")]
    Home {},
    #[route("/spells/:id")]
    SpellPage { id: String },
    #[route("/about")]
    About {},
    #[route("/:..route")]
    NotFound { route: Vec<String> },
}
