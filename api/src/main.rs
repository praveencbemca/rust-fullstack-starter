use std::error::Error;

use tokio::net::TcpListener;
use tracing::info;
use tracing_subscriber::EnvFilter;

use rust_fullstack_api::{config::AppConfig, create_app};

// fn main() {
//     println!("Hello, world!");
// }

#[tokio::main]
async fn main() -> Result<(), Box<dyn Error>> {
    // Load environment variables
    dotenvy::dotenv().ok();

    // Load application configuration
    let config = AppConfig::from_env()?;

    // Initialize application logging
    tracing_subscriber::fmt()
        .with_env_filter(
            EnvFilter::try_new(config.log_filter.clone())
                .unwrap_or_else(|_| EnvFilter::new("info")),
        )
        .init();

    // Create application
    let app = create_app();

    // Bind HTTP server
    let address = format!("{}:{}", config.host, config.port);
    let listener = TcpListener::bind(&address).await?;

    info!("API server running at http://{}", address);

    // Start server
    axum::serve(listener, app).await?;

    Ok(())
}
