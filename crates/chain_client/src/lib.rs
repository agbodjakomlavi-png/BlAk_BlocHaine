//! Off-chain client interface to the Anchor `agreement_escrow` program.
//! Communicates with Solana RPC; does not share Anchor crate versions with the app workspace.

use async_trait::async_trait;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ChainConfig {
    pub cluster: String,
    pub rpc_url: String,
    pub program_id: String,
    pub usdc_mint: String,
    pub eurc_mint: String,
}

impl ChainConfig {
    pub fn validate_devnet_only(&self) -> Result<(), ChainClientError> {
        if self.cluster != "devnet" {
            return Err(ChainClientError::Config(
                "only Solana Devnet is allowed in this phase".into(),
            ));
        }
        if self.usdc_mint != "4zMMC9srt5Ri5X14GAgXhaHii3GnPAEERYPJgZJDncDU" {
            return Err(ChainClientError::Config(
                "USDC mint does not match Circle Devnet official address".into(),
            ));
        }
        if self.eurc_mint != "HzwqbKZw8HxMN6bF2yFZNrht3c2iXXzpKcFu7uBEDKtr" {
            return Err(ChainClientError::Config(
                "EURC mint does not match Circle Devnet official address".into(),
            ));
        }
        Ok(())
    }
}

#[derive(Debug, thiserror::Error)]
pub enum ChainClientError {
    #[error("config: {0}")]
    Config(String),
    #[error("rpc: {0}")]
    Rpc(String),
    #[error("not implemented: {0}")]
    NotImplemented(String),
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EscrowStatus {
    pub agreement_id: String,
    pub status: String,
    pub amount: u64,
    pub mint: String,
}

#[async_trait]
pub trait EscrowClient: Send + Sync {
    async fn get_agreement_status(
        &self,
        agreement_id: &str,
    ) -> Result<EscrowStatus, ChainClientError>;
}

pub struct PlaceholderEscrowClient {
    pub config: ChainConfig,
}

#[async_trait]
impl EscrowClient for PlaceholderEscrowClient {
    async fn get_agreement_status(
        &self,
        _agreement_id: &str,
    ) -> Result<EscrowStatus, ChainClientError> {
        self.config.validate_devnet_only()?;
        Err(ChainClientError::NotImplemented(
            "RPC escrow reads require deployed program + IDL".into(),
        ))
    }
}
