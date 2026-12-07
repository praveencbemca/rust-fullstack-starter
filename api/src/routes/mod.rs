use axum::{Router, routing::get};

use crate::handlers::health::health;

pub fn create_routes() -> Router {
    Router::new().route("/api/health", get(health))
}
