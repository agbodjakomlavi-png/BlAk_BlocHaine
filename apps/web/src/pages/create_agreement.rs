#![allow(non_snake_case)]

use dioxus::prelude::*;

use crate::components::PageTitle;

#[component]
pub fn CreateAgreement() -> Element {
    rsx! {
        PageTitle { title: "Create Agreement", subtitle: "Draft a structured agreement. Material changes create a new version." }
        form { style: "display: grid; gap: 0.75rem; max-width: 520px;", label { "Title" input { r#type: "text", style: "width: 100%; padding: 0.4rem;" } } label { "Description" textarea { style: "width: 100%; min-height: 100px;" } } label { "Reference currency" select { option { "USD" } option { "EUR" } option { "XOF" } } } button { r#type: "button", "Save draft (API pending persistence)" } }
    }
}
