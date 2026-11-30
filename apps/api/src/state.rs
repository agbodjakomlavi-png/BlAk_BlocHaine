use std::sync::Arc;

use chain_client::ChainConfig;
use currency_engine::CurrencyCatalog;
use fx_engine::MockFxProvider;
use infrastructure::{
    BackupManager, DatabaseManager, RedisManager, StorageConfig, SupabaseConfig, UpdateManager,
};
use payment_engine::PartnerRegistry;
use x402_adapter::PayAiFacilitator;

use crate::config::AppConfig;

#[derive(Clone)]
pub struct AppState {
    pub config: Arc<AppConfig>,
    pub db: Option<Arc<DatabaseManager>>,
    pub redis: Option<Arc<RedisManager>>,
    pub currencies: Arc<CurrencyCatalog>,
    pub supabase: Arc<SupabaseConfig>,
    pub storage: Arc<StorageConfig>,
    pub backups: Arc<BackupManager>,
    pub updates: Arc<UpdateManager>,
    #[allow(dead_code)]
    pub chain: Arc<ChainConfig>,
    #[allow(dead_code)]
    pub fx: Arc<MockFxProvider>,
    #[allow(dead_code)]
    pub partners: Arc<PartnerRegistry>,
    #[allow(dead_code)]
    pub x402: Arc<PayAiFacilitator>,
}

impl AppState {
    pub async fn new(config: AppConfig) -> anyhow::Result<Self> {
        let currencies = CurrencyCatalog::bootstrap_minimal()?;
        let chain = ChainConfig {
            cluster: config.solana_cluster.clone(),
            rpc_url: config.solana_rpc_url.clone(),
            program_id: config.solana_program_id.clone(),
            usdc_mint: config.usdc_devnet_mint.clone(),
            eurc_mint: config.eurc_devnet_mint.clone(),
        };
        chain.validate_devnet_only()?;

        let x402 = PayAiFacilitator::new(
            config.payai_base_url.clone(),
            config.x402_network.clone(),
            config.x402_scheme.clone(),
        );

        let db = match DatabaseManager::connect_pooled(
            &config.database_url,
            &config.neon_database_name,
        )
        .await
        {
            Ok(mgr) => {
                tracing::info!(
                    db = %config.neon_database_name,
                    endpoint_hint = %config.neon_endpoint_hint,
                    "Neon PostgreSQL connected"
                );
                Some(Arc::new(mgr))
            }
            Err(e) => {
                tracing::warn!(error = %e, "Neon unavailable — API degraded (writes refused)");
                None
            }
        };

        let redis = if config.redis_enabled {
            match RedisManager::connect(&config.redis_url).await {
                Ok(mgr) => {
                    tracing::info!(host = %config.redis_host, "Upstash Redis connected");
                    Some(Arc::new(mgr))
                }
                Err(e) => {
                    tracing::warn!(error = %e, "Redis unavailable — cache degraded; rate-limit FAIL_CLOSED");
                    None
                }
            }
        } else {
            None
        };

        let supabase = SupabaseConfig::from_env_flags(
            config.supabase_enabled,
            config.supabase_url.clone(),
            &config.supabase_publishable_key,
            &config.supabase_database_url,
        );
        let _ = supabase.ensure_disabled_for_finance();

        let storage = StorageConfig::from_parts(
            config.neon_storage_enabled,
            config.neon_storage_bucket.clone(),
            config.aws_region.clone(),
            &config.aws_endpoint_url_s3,
            &config.aws_access_key_id,
            &config.aws_secret_access_key,
        );

        let updates = UpdateManager::from_env(
            config.update_manager_enabled,
            config.deployment_version.clone(),
            config.deployment_env.clone(),
        );

        Ok(Self {
            config: Arc::new(config),
            db,
            redis,
            currencies: Arc::new(currencies),
            supabase: Arc::new(supabase),
            storage: Arc::new(storage),
            backups: Arc::new(BackupManager::new()),
            updates: Arc::new(updates),
            chain: Arc::new(chain),
            fx: Arc::new(MockFxProvider),
            partners: Arc::new(PartnerRegistry::new()),
            x402: Arc::new(x402),
        })
    }
}
