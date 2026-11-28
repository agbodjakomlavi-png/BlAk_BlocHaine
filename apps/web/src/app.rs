#![allow(non_snake_case)]
#![allow(unreachable_code)] // Dioxus Routable macro emits an unreachable helper call

use dioxus::prelude::*;

use crate::layouts::MainLayout;
use crate::pages::*;

#[derive(Routable, Clone, PartialEq, Debug)]
#[rustfmt::skip]
pub enum Route {
    #[layout(MainLayout)]
        #[route("/")]
        Dashboard {},
        #[route("/agreements/new")]
        CreateAgreement {},
        #[route("/agreements/:id")]
        AgreementDetails { id: String },
        #[route("/agreements/:id/review")]
        AgreementReview { id: String },
        #[route("/wallet")]
        WalletConnection {},
        #[route("/escrow/:id")]
        EscrowMonitoring { id: String },
        #[route("/delivery/:id")]
        Delivery { id: String },
        #[route("/disputes")]
        DisputeCenter {},
        #[route("/currencies")]
        CurrencySelection {},
        #[route("/transactions")]
        TransactionHistory {},
        #[route("/settings")]
        Settings {},
        #[route("/admin/infrastructure")]
        InfrastructureAdmin {},
}

pub fn App() -> Element {
    rsx! {
        Router::<Route> {}
    }
}
