#![allow(non_snake_case)]

use dioxus::prelude::*;

use crate::components::PageTitle;

#[component]
pub fn AgreementDetails(id: String) -> Element {
    rsx! {
        PageTitle { title: "Agreement Details", subtitle: "Inspect terms, hashes, and participant acceptance." }
        p { "Agreement ID: {id}" } crate::components::HashDisplay { value: "hash pending".to_string() }
    }
}
