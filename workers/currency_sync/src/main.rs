//! Refreshes ISO/SIX currency catalog snapshots
//! Foundation scaffold — polling loops not enabled yet.

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    dotenvy::dotenv().ok();
    tracing_subscriber::fmt::init();
    tracing::info!("currency_sync worker started (scaffold — no side effects)");
    Ok(())
}
