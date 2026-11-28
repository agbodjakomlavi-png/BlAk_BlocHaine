use axum::extract::State;
use axum::Json;
use serde_json::{json, Value};

use crate::state::AppState;

pub async fn list(State(state): State<AppState>) -> Json<Value> {
    Json(json!({
        "assets": [
            {
                "symbol": "USDC",
                "mint": state.config.usdc_devnet_mint,
                "decimals": 6,
                "network": "solana-devnet",
                "source": "Circle official Devnet"
            },
            {
                "symbol": "EURC",
                "mint": state.config.eurc_devnet_mint,
                "decimals": 6,
                "network": "solana-devnet",
                "source": "Circle official Devnet"
            }
        ],
        "mainnet_enabled": false
    }))
}
