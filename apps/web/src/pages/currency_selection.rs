#![allow(non_snake_case)]

use dioxus::prelude::*;

use crate::components::PageTitle;

#[component]
pub fn CurrencySelection() -> Element {
    rsx! {
        PageTitle { title: "Currency Selection", subtitle: "Choose reference currency and view settlement asset." }
        p { "Settlement assets: USDC (primary), EURC (prepared) on Solana Devnet." }
    }
}
