//! Indexes Devnet escrow transactions into PostgreSQL
//! Foundation scaffold — polling loops not enabled yet.

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    dotenvy::dotenv().ok();
    tracing_subscriber::fmt::init();
    tracing::info!("chain_indexer worker started (scaffold — no side effects)");
    Ok(())
}
