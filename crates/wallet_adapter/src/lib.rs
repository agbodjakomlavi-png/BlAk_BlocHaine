//! Wallet adapter abstraction for Dioxus WASM.
//!
//! Direct Wallet Standard ↔ Dioxus WASM binding is not claimed as operational.
//! Private keys must NEVER be stored or handled by the application.

use async_trait::async_trait;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub enum WalletConnectionState {
    Disconnected,
    Connecting,
    Connected { public_key: String },
    Error { message: String },
}

#[derive(Debug, thiserror::Error)]
pub enum WalletError {
    #[error("not connected")]
    NotConnected,
    #[error("user rejected")]
    UserRejected,
    #[error("unsupported in this build: {0}")]
    Unsupported(String),
}

#[async_trait]
pub trait WalletAdapter: Send + Sync {
    fn state(&self) -> WalletConnectionState;
    async fn connect(&mut self) -> Result<String, WalletError>;
    async fn disconnect(&mut self) -> Result<(), WalletError>;
    async fn sign_message(&self, message: &[u8]) -> Result<Vec<u8>, WalletError>;
}

/// Safe default — never pretends a wallet is connected.
#[derive(Debug)]
pub struct NullWalletAdapter {
    state: WalletConnectionState,
}

impl Default for NullWalletAdapter {
    fn default() -> Self {
        Self::new()
    }
}

impl NullWalletAdapter {
    pub fn new() -> Self {
        Self {
            state: WalletConnectionState::Disconnected,
        }
    }
}

#[async_trait]
impl WalletAdapter for NullWalletAdapter {
    fn state(&self) -> WalletConnectionState {
        self.state.clone()
    }

    async fn connect(&mut self) -> Result<String, WalletError> {
        self.state = WalletConnectionState::Error {
            message: "Wallet Standard WASM bridge not wired yet".into(),
        };
        Err(WalletError::Unsupported(
            "Configure a verified Wallet Standard adapter before enabling connect".into(),
        ))
    }

    async fn disconnect(&mut self) -> Result<(), WalletError> {
        self.state = WalletConnectionState::Disconnected;
        Ok(())
    }

    async fn sign_message(&self, _message: &[u8]) -> Result<Vec<u8>, WalletError> {
        Err(WalletError::NotConnected)
    }
}
