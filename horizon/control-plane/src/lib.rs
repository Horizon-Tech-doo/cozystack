use axum::{routing::get, Router};

pub mod claims;

/// Builds the application router. Tests and main both use this.
pub fn app() -> Router {
    Router::new().route("/healthz", get(|| async { "ok" }))
}
