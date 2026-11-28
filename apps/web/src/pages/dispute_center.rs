#![allow(non_snake_case)]

use dioxus::prelude::*;

use crate::components::PageTitle;

#[component]
pub fn DisputeCenter() -> Element {
    rsx! {
        PageTitle { title: "Dispute Center", subtitle: "Open and track disputes. AI never arbitrates." }
        p { "No active disputes in foundation phase." }
    }
}
