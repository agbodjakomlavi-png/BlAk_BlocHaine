//! Live connectivity checks against local .env (skipped if services disabled/missing).
//! Never prints secrets or full connection strings.

use infrastructure::{DatabaseManager, RedisManager, SETUP_CHECK_KEY};

fn load_env() {
    let _ = dotenvy::dotenv();
}

#[tokio::test]
async fn neon_select_one_and_identity() {
    load_env();
    let url = std::env::var("DATABASE_URL").unwrap_or_default();
    if url.is_empty() || url.contains("localhost") {
        eprintln!("SKIP neon: DATABASE_URL not pointing to Neon");
        return;
    }
    let expected = std::env::var("NEON_DATABASE_NAME").unwrap_or_else(|_| "Sollana".into());
    let mgr = DatabaseManager::connect_pooled(&url, &expected)
        .await
        .expect("Neon pooled connect");
    mgr.verify_identity().await.expect("database identity");
    infrastructure::ping(&mgr.pool).await.expect("SELECT 1");
    eprintln!("OK neon: connected + identity verified (secrets not printed)");
}

#[tokio::test]
async fn upstash_ping_and_setup_check() {
    load_env();
    let enabled = std::env::var("REDIS_ENABLED").unwrap_or_else(|_| "true".into()) == "true";
    let url = std::env::var("REDIS_URL").unwrap_or_default();
    if !enabled || url.is_empty() {
        eprintln!("SKIP redis: disabled or REDIS_URL empty");
        return;
    }
    let mgr = RedisManager::connect(&url).await.expect("Upstash connect");
    let pong = mgr.ping().await.expect("PING");
    assert!(pong.eq_ignore_ascii_case("PONG"));
    mgr.setup_check().await.expect("setup-check key");
    // Ensure diagnostic key is gone
    let leftover = mgr.get(SETUP_CHECK_KEY).await.expect("get");
    assert!(leftover.is_none());
    eprintln!("OK upstash: PING + setup-check (secrets not printed)");
}
