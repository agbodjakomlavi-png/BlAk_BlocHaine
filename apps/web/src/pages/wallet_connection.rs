#![allow(non_snake_case)]

use dioxus::prelude::*;

use crate::components::PageTitle;

#[component]
pub fn WalletConnection() -> Element {
    rsx! {
        PageTitle { title: "Wallet Connection", subtitle: "Connect a Solana wallet on Devnet." }
        crate::wallet::WalletPanel {}
    }
}
