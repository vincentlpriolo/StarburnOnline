#![allow(unused)]

mod actors;
mod api;
mod config;
mod db;
mod engine;
mod models;

use tracing::info;

#[tokio::main]
async fn main() {
    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| "starburn_backend=debug,info".into()),
        )
        .init();

    info!("=== STARBURN ONLINE ===");
    info!("Ring 1 — Structural Foundation");
    info!("All model structs loaded. No simulation, no database, no API.");
    info!("Ready for Ring 2 development.");
}
