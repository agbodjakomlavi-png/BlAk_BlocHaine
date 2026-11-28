#![allow(non_snake_case)]

use dioxus::prelude::*;

use crate::components::PageTitle;

#[component]
pub fn Delivery(id: String) -> Element {
    rsx! {
        PageTitle { title: "Delivery", subtitle: "Record delivery evidence hashes (documents stay off-chain)." }
        p { "Delivery flow for {id}." }
    }
}
