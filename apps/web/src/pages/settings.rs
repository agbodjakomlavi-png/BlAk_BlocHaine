#![allow(non_snake_case)]

use dioxus::prelude::*;

use crate::components::PageTitle;

#[component]
pub fn Settings() -> Element {
    rsx! {
        PageTitle { title: "Settings", subtitle: "Language, currency preferences, and network display." }
        p { "AI secrets are never stored in the frontend." }
    }
}
