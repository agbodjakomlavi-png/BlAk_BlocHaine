use anyhow::{bail, Context, Result};

#[derive(Debug, Clone)]
#[allow(dead_code)] // Fields are loaded for future wiring; secrets must stay server-side.
pub struct AppConfig {
    pub app_env: String,
    pub port: u16,
    pub database_url: String,
    pub solana_cluster: String,
    pub solana_rpc_url: String,
    pub solana_program_id: String,
    pub usdc_devnet_mint: String,
    pub eurc_devnet_mint: String,
    pub ai_provider: String,
    pub ai_base_url: String,
    pub ai_api_key: String,
    pub ai_model: String,
    pub fx_provider: String,
    pub fx_api_key: String,
    pub x402_version: String,
    pub x402_scheme: String,
    pub x402_network: String,
    pub payai_base_url: String,
    pub app_secret: String,
}

impl AppConfig {
    pub fn from_env() -> Result<Self> {
        Ok(Self {
            app_env: std::env::var("APP_ENV").unwrap_or_else(|_| "development".into()),
            port: std::env::var("APP_PORT")
                .unwrap_or_else(|_| "8080".into())
                .parse()
                .context("APP_PORT")?,
            database_url: std::env::var("DATABASE_URL").unwrap_or_else(|_| {
                "postgres://agreement:agreement@localhost:5432/agreement_platform".into()
            }),
            solana_cluster: std::env::var("SOLANA_CLUSTER").unwrap_or_else(|_| "devnet".into()),
            solana_rpc_url: std::env::var("SOLANA_RPC_URL")
                .unwrap_or_else(|_| "https://api.devnet.solana.com".into()),
            solana_program_id: std::env::var("SOLANA_PROGRAM_ID").unwrap_or_default(),
            usdc_devnet_mint: std::env::var("USDC_DEVNET_MINT")
                .unwrap_or_else(|_| "4zMMC9srt5Ri5X14GAgXhaHii3GnPAEERYPJgZJDncDU".into()),
            eurc_devnet_mint: std::env::var("EURC_DEVNET_MINT")
                .unwrap_or_else(|_| "HzwqbKZw8HxMN6bF2yFZNrht3c2iXXzpKcFu7uBEDKtr".into()),
            ai_provider: std::env::var("AI_PROVIDER").unwrap_or_else(|_| "mock".into()),
            ai_base_url: std::env::var("AI_BASE_URL")
                .unwrap_or_else(|_| "https://api.openai.com/v1".into()),
            ai_api_key: std::env::var("AI_API_KEY").unwrap_or_default(),
            ai_model: std::env::var("AI_MODEL").unwrap_or_else(|_| "gpt-4o-mini".into()),
            fx_provider: std::env::var("FX_PROVIDER").unwrap_or_else(|_| "mock".into()),
            fx_api_key: std::env::var("FX_API_KEY").unwrap_or_default(),
            x402_version: std::env::var("X402_VERSION").unwrap_or_else(|_| "2".into()),
            x402_scheme: std::env::var("X402_SCHEME").unwrap_or_else(|_| "exact".into()),
            x402_network: std::env::var("X402_NETWORK")
                .unwrap_or_else(|_| "solana:EtWTRABZaYq6iMfeYKouRu166VU2xqa1".into()),
            payai_base_url: std::env::var("PAYAI_BASE_URL")
                .unwrap_or_else(|_| "https://facilitator.payai.network".into()),
            app_secret: std::env::var("APP_SECRET").unwrap_or_else(|_| "dev-only-change-me".into()),
        })
    }

    pub fn validate(&self) -> Result<()> {
        if self.solana_cluster != "devnet" {
            bail!("SOLANA_CLUSTER must be devnet in this phase");
        }
        if self.usdc_devnet_mint != "4zMMC9srt5Ri5X14GAgXhaHii3GnPAEERYPJgZJDncDU" {
            bail!("USDC_DEVNET_MINT mismatch vs Circle official Devnet mint");
        }
        if self.eurc_devnet_mint != "HzwqbKZw8HxMN6bF2yFZNrht3c2iXXzpKcFu7uBEDKtr" {
            bail!("EURC_DEVNET_MINT mismatch vs Circle official Devnet mint");
        }
        Ok(())
    }
}
