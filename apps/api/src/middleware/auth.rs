use axum::extract::Request;
use axum::http::StatusCode;
use axum::middleware::Next;
use axum::response::Response;

/// Placeholder auth middleware — rejects missing Authorization on protected routes when enabled.
#[allow(dead_code)]
pub async fn require_bearer(req: Request, next: Next) -> Result<Response, StatusCode> {
    match req.headers().get(axum::http::header::AUTHORIZATION) {
        Some(_) => Ok(next.run(req).await),
        None => Err(StatusCode::UNAUTHORIZED),
    }
}
