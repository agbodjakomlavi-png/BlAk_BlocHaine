#![allow(non_snake_case)]

use dioxus::prelude::*;

use crate::components::PageTitle;

#[component]
pub fn EscrowMonitoring(id: String) -> Element {
    rsx! {
        PageTitle { title: "Escrow Monitoring", subtitle: "On-chain vault status for an agreement." }
        p { "Escrow monitoring for {id}. Fund movements require completed Anchor security checks." }
    }
}
