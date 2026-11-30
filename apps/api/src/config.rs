use anyhow::{bail, Context, Result};

#[derive(Debug, Clone)]
#[allow(dead_code)] // Secrets stay server-side; unused fields are for upcoming wiring.
pub struct AppConfig {
    pub app_name: String,
    pub app_env: String,
    pub port: u16,
    pub database_url: String,
    pub database_url_direct: String,
    pub neon_database_name: String,
    pub neon_endpoint_hint: String,
    pub redis_url: String,
    pub redis_enabled: bool,
    pub redis_host: String,
    pub supabase_enabled: bool,
    pub supabase_url: String,
    pub supabase_publishable_key: String,
    pub supabase_database_url: String,
    pub neon_storage_enabled: bool,
    pub neon_storage_bucket: String,
    pub aws_endpoint_url_s3: String,
    pub aws_access_key_id: String,
    pub aws_secret_access_key: String,
    pub aws_region: String,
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
    pub update_manager_enabled: bool,
    pub deployment_env: String,
    pub deployment_version: String,
}

impl AppConfig {
    pub fn from_env() -> Result<Self> {
        Ok(Self {
            app_name: std::env::var("APP_NAME").unwrap_or_else(|_| "agreement-platform".into()),
            app_env: std::env::var("APP_ENV").unwrap_or_else(|_| "development".into()),
            port: std::env::var("APP_PORT")
                .unwrap_or_else(|_| "8080".into())
                .parse()
                .context("APP_PORT")?,
            database_url: std::env::var("DATABASE_URL").unwrap_or_default(),
            database_url_direct: std::env::var("DATABASE_URL_DIRECT").unwrap_or_default(),
            neon_database_name: std::env::var("NEON_DATABASE_NAME")
                .unwrap_or_else(|_| "Sollana".into()),
            neon_endpoint_hint: std::env::var("NEON_ENDPOINT_HINT")
                .unwrap_or_else(|_| "ep-solitary-flower-be8s5gwg".into()),
            redis_url: std::env::var("REDIS_URL").unwrap_or_default(),
            redis_enabled: std::env::var("REDIS_ENABLED").unwrap_or_else(|_| "true".into())
                == "true",
            redis_host: std::env::var("REDIS_HOST")
                .unwrap_or_else(|_| "sincere-turtle-41507.upstash.io".into()),
            supabase_enabled: std::env::var("SUPABASE_ENABLED").unwrap_or_else(|_| "false".into())
                == "true",
            supabase_url: std::env::var("SUPABASE_URL").unwrap_or_else(|_| {
                "https://wnzlnipfpdqrqlqnlsco.supabase.co".into()
            }),
            supabase_publishable_key: std::env::var("SUPABASE_PUBLISHABLE_KEY")
                .unwrap_or_default(),
            supabase_database_url: std::env::var("SUPABASE_DATABASE_URL").unwrap_or_default(),
            neon_storage_enabled: std::env::var("NEON_STORAGE_ENABLED")
                .unwrap_or_else(|_| "false".into())
                == "true",
            neon_storage_bucket: std::env::var("NEON_STORAGE_BUCKET")
                .unwrap_or_else(|_| "agreement-documents".into()),
            aws_endpoint_url_s3: std::env::var("AWS_ENDPOINT_URL_S3").unwrap_or_default(),
            aws_access_key_id: std::env::var("AWS_ACCESS_KEY_ID").unwrap_or_default(),
            aws_secret_access_key: std::env::var("AWS_SECRET_ACCESS_KEY").unwrap_or_default(),
            aws_region: std::env::var("AWS_REGION").unwrap_or_else(|_| "us-east-2".into()),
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
            update_manager_enabled: std::env::var("UPDATE_MANAGER_ENABLED")
                .unwrap_or_else(|_| "true".into())
                == "true",
            deployment_env: std::env::var("DEPLOYMENT_ENV")
                .unwrap_or_else(|_| "development".into()),
            deployment_version: std::env::var("DEPLOYMENT_VERSION")
                .unwrap_or_else(|_| "0.1.0".into()),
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
        if self.supabase_database_url.contains("[YOUR-DATABASE-PASSWORD]") {
            bail!("SUPABASE_DATABASE_URL still contains placeholder password");
        }
        Ok(())
    }
}
