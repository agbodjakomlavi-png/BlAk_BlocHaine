#![allow(non_snake_case)]

use dioxus::prelude::*;

use crate::components::PageTitle;

#[component]
pub fn Dashboard() -> Element {
    rsx! {
        PageTitle { title: "Dashboard", subtitle: "Overview of agreements, escrow, and settlement readiness." }
        p { "Foundation build — modules are scaffolded and extensible." }
    }
}
