pub mod config;
pub mod handlers;
pub mod routes;

use axum::Router;
use tower::ServiceBuilder;
use tower_http::trace::TraceLayer;

pub fn create_app() -> Router {
    routes::create_routes().layer(ServiceBuilder::new().layer(TraceLayer::new_for_http()))
}
