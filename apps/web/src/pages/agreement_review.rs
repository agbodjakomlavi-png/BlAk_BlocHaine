#![allow(non_snake_case)]

use dioxus::prelude::*;

use crate::components::PageTitle;

#[component]
pub fn AgreementReview(id: String) -> Element {
    rsx! {
        PageTitle { title: "Agreement Review", subtitle: "Review canonical terms before acceptance." }
        p { "Review agreement {id}. Accepted conditions cannot be silently modified." }
    }
}
