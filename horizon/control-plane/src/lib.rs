use axum::{routing::get, Router};

pub mod claims;
pub mod roles;
pub mod org;

/// Builds the application router. Tests and main both use this.
pub fn app() -> Router {
    Router::new().route("/healthz", get(|| async { "ok" }))
}
