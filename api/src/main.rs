mod database;
mod entity;
mod error;
mod router;

use crate::router::*;
use std::sync::Arc;

use anyhow::Result;
use axum::{Router, routing::get};
use dotenvy::dotenv;
use sea_orm::DatabaseConnection;

pub struct AppState {
    db: DatabaseConnection,
}
pub type SharedState = Arc<AppState>;

#[tokio::main]
async fn main() -> Result<()> {
    dotenv().ok();

    tracing_subscriber::fmt::init();
    let db = database::establish_connection().await?;
    let state = Arc::new(AppState { db });

    let app = Router::<SharedState>::new()
        .route("/", get(root))
        .merge(users_router())
        .with_state(state);

    let listener = tokio::net::TcpListener::bind("0.0.0.0:3000").await?;
    axum::serve(listener, app).await?;
    Ok(())
}

async fn root() -> &'static str {
    "Hello, World!"
}