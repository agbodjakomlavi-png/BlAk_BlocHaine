//! Reconciles off-chain payment provider statuses
//! Foundation scaffold — polling loops not enabled yet.

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    dotenvy::dotenv().ok();
    tracing_subscriber::fmt::init();
    tracing::info!("payment_reconciler worker started (scaffold — no side effects)");
    Ok(())
}
