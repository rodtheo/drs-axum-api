pub mod config;
pub mod state;
pub mod handlers;
pub mod models;
pub mod repositories;

use axum::{response::Json, routing::get, Router, serve::Serve};
use tokio::net::TcpListener;
use serde_json::{json, Value};

use crate::state::AppState;
use crate::handlers::service_info::get_service_info;
use std::env;

pub async fn run() -> Result<Serve<TcpListener, Router, Router>, std::io::Error> {

    // Load environment variables from .env file
    dotenvy::dotenv().ok();

    let database_url = env::var("DATABASE_URL").expect("DATABASE_URL must be set");
    let app_state = AppState::new(&database_url).await.expect("Failed to connect to the database");

    let app = Router::new()
                        .route("/health_check", get(health_check))
                        .route("/ga4gh/drs/v1/service-info", get(get_service_info))
                        .with_state(app_state);

    let listener = tokio::net::TcpListener::bind("0.0.0.0:3000").await?;
    println!("Server is running on http://0.0.0.0:3000");
    let server = axum::serve(listener, app);
    Ok(server)
}

async fn health_check() -> Json<Value> {
    Json(json!({
        "status": "ok",
        "message": "Server is running"
    }))
}
