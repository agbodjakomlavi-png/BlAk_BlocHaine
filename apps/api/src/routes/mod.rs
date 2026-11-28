mod agreements;
mod ai;
mod assets;
mod currencies;
mod fx;
mod health;
mod transactions;
mod x402_demo;

use axum::http::{header, HeaderValue, Method};
use axum::middleware;
use axum::routing::{get, post};
use axum::Router;
use tower_http::cors::CorsLayer;
use tower_http::trace::TraceLayer;

use crate::middleware::log_requests;
use crate::state::AppState;

pub fn build_router(state: AppState) -> Router {
    let cors = CorsLayer::new()
        .allow_origin(HeaderValue::from_static("http://localhost:8080"))
        .allow_methods([Method::GET, Method::POST, Method::OPTIONS])
        .allow_headers([header::AUTHORIZATION, header::CONTENT_TYPE]);

    Router::new()
        .route("/health", get(health::health))
        .route("/health/live", get(health::live))
        .route("/health/ready", get(health::ready))
        .route("/health/dependencies", get(health::dependencies))
        .route("/ready", get(health::ready))
        .route("/version", get(health::version))
        .route("/metrics", get(health::metrics))
        .route("/api/v1/agreements", post(agreements::create))
        .route("/api/v1/agreements/{id}", get(agreements::get))
        .route("/api/v1/agreements/{id}/accept", post(agreements::accept))
        .route("/api/v1/agreements/{id}/verify", post(agreements::verify))
        .route("/api/v1/agreements/{id}/deliver", post(agreements::deliver))
        .route("/api/v1/currencies", get(currencies::list))
        .route("/api/v1/assets", get(assets::list))
        .route("/api/v1/fx/quote", post(fx::quote))
        .route("/api/v1/ai/structure", post(ai::structure))
        .route("/api/v1/transactions", get(transactions::list))
        .route("/api/v1/x402/demo", get(x402_demo::demo_paid_info))
        .layer(middleware::from_fn(log_requests))
        .layer(TraceLayer::new_for_http())
        .layer(cors)
        .with_state(state)
}
