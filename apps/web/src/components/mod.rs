#![allow(non_snake_case)]

use dioxus::prelude::*;

#[component]
pub fn LanguageSelector() -> Element {
    let mut lang = use_signal(|| "en".to_string());
    rsx! {
        select {
            style: "background: transparent; color: inherit; border: 1px solid rgba(255,255,255,0.25); padding: 0.25rem 0.4rem;",
            onchange: move |e| lang.set(e.value()),
            option { value: "en", "EN" }
            option { value: "fr", "FR" }
            option { value: "es", "ES" }
        }
    }
}

#[component]
pub fn NetworkBadge() -> Element {
    rsx! {
        span {
            style: "font-size: 0.75rem; padding: 0.2rem 0.5rem; border: 1px solid #3dd6c6; color: #3dd6c6;",
            "Solana Devnet"
        }
    }
}

#[component]
pub fn HashDisplay(value: String) -> Element {
    rsx! {
        code {
            style: "font-size: 0.8rem; word-break: break-all; background: rgba(0,0,0,0.25); padding: 0.35rem 0.5rem; display: inline-block;",
            "{value}"
        }
    }
}

#[component]
pub fn PageTitle(title: &'static str, subtitle: &'static str) -> Element {
    rsx! {
        div {
            style: "margin-bottom: 1.25rem;",
            h1 { style: "margin: 0 0 0.35rem 0; font-size: 1.75rem;", "{title}" }
            p { style: "margin: 0; opacity: 0.8;", "{subtitle}" }
        }
    }
}
