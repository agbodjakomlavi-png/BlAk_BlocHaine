#![allow(non_snake_case)]

use dioxus::prelude::*;

use crate::components::PageTitle;

#[component]
pub fn TransactionHistory() -> Element {
    rsx! {
        PageTitle { title: "Transaction History", subtitle: "Signatures and statuses from the chain indexer." }
        p { "Empty until chain_indexer is connected." }
    }
}
