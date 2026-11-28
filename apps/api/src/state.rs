use std::sync::Arc;

use chain_client::ChainConfig;
use currency_engine::CurrencyCatalog;
use fx_engine::MockFxProvider;
use payment_engine::PartnerRegistry;
use sqlx::PgPool;
use x402_adapter::PayAiFacilitator;

use crate::config::AppConfig;

#[derive(Clone)]
pub struct AppState {
    pub config: Arc<AppConfig>,
    pub db: Option<PgPool>,
    pub currencies: Arc<CurrencyCatalog>,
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

        let db = match infrastructure::connect(&config.database_url).await {
            Ok(pool) => {
                tracing::info!("PostgreSQL connected");
                Some(pool)
            }
            Err(e) => {
                tracing::warn!(error = %e, "PostgreSQL unavailable — API runs in degraded mode");
                None
            }
        };
        Ok(Self {
            config: Arc::new(config),
            db,
            currencies: Arc::new(currencies),
            chain: Arc::new(chain),
            fx: Arc::new(MockFxProvider),
            partners: Arc::new(PartnerRegistry::new()),
            x402: Arc::new(x402),
        })
    }
}
