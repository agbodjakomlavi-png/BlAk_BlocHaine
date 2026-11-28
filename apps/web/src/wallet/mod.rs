#![allow(non_snake_case)]

use dioxus::prelude::*;
use wallet_adapter::{NullWalletAdapter, WalletAdapter, WalletConnectionState};

#[component]
pub fn WalletPanel() -> Element {
    let mut status = use_signal(|| "Disconnected".to_string());
    let mut pubkey = use_signal(|| None::<String>);

    rsx! {
        div {
            p { "State: {status}" }
            if let Some(pk) = pubkey() {
                p { "Public key: {pk}" }
            }
            button {
                style: "padding: 0.5rem 0.9rem; cursor: pointer;",
                onclick: move |_| {
                    spawn(async move {
                        let mut adapter = NullWalletAdapter::new();
                        match adapter.connect().await {
                            Ok(pk) => {
                                pubkey.set(Some(pk));
                                status.set("Connected".into());
                            }
                            Err(e) => {
                                status.set(format!("Error: {e}"));
                                if let WalletConnectionState::Error { message } = adapter.state() {
                                    status.set(format!("Not connected — {message}"));
                                }
                            }
                        }
                    });
                },
                "Connect wallet"
            }
            p {
                style: "opacity: 0.75; font-size: 0.85rem;",
                "Private keys are never stored. Wallet Standard WASM bridge is prepared as an interface only."
            }
        }
    }
}
