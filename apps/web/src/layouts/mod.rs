#![allow(non_snake_case)]

use dioxus::prelude::*;

use crate::app::Route;
use crate::components::{LanguageSelector, NetworkBadge};

#[component]
pub fn MainLayout() -> Element {
    rsx! {
        div {
            class: "app-shell",
            style: "font-family: 'Segoe UI', system-ui, sans-serif; margin: 0; min-height: 100vh; background: linear-gradient(160deg, #0b1f2a 0%, #143447 45%, #1b4d4f 100%); color: #e8f1f5;",
            header {
                style: "display: flex; justify-content: space-between; align-items: center; padding: 1rem 1.5rem; border-bottom: 1px solid rgba(255,255,255,0.08);",
                div {
                    style: "font-size: 1.35rem; font-weight: 700; letter-spacing: 0.02em;",
                    "Agreement Platform"
                }
                nav {
                    style: "display: flex; gap: 0.85rem; flex-wrap: wrap; font-size: 0.9rem;",
                    Link { to: Route::Dashboard {}, "Dashboard" }
                    Link { to: Route::CreateAgreement {}, "Create" }
                    Link { to: Route::WalletConnection {}, "Wallet" }
                    Link { to: Route::DisputeCenter {}, "Disputes" }
                    Link { to: Route::CurrencySelection {}, "Currency" }
                    Link { to: Route::TransactionHistory {}, "Transactions" }
                    Link { to: Route::Settings {}, "Settings" }
                    Link { to: Route::InfrastructureAdmin {}, "Infra" }
                }
                div {
                    style: "display: flex; gap: 0.75rem; align-items: center;",
                    LanguageSelector {}
                    NetworkBadge {}
                }
            }
            main {
                style: "padding: 1.5rem; max-width: 1100px; margin: 0 auto;",
                Outlet::<Route> {}
            }
        }
    }
}
