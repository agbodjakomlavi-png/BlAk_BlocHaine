# Compatibility Matrix

Documented from the initialization environment audit (2026-11-28).

## Host environment (verified)

| Tool | Status | Version |
|------|--------|---------|
| Rust / rustc | Installed | 1.100.0 |
| Cargo | Installed | 1.100.0 |
| rustup target `wasm32-unknown-unknown` | Added during init | — |
| Git | Installed | 2.53.0.windows.2 |
| Docker | Installed | 29.4.0 |
| Docker Compose | Installed | v5.1.2 |
| Node.js | Installed | v24.14.1 |
| Solana CLI | **Missing** | — |
| Anchor CLI / AVM | **Missing** | — |
| Dioxus CLI (`dx`) | **Missing** | — |
| PostgreSQL client (`psql`) | **Missing** (Docker image used) | postgres:16-alpine |
| Disk (C:) | Low free space (~5 GB) | Monitor builds |
| Disk (E:) | ~22 GB free | Workspace drive |

## Selected application dependency pins

| Crate | Version | Rationale |
|-------|---------|-----------|
| edition | 2021 | Broad WASM / toolchain compatibility |
| tokio | 1.43 | Stable async runtime |
| axum | 0.8 | Aligns with Dioxus 0.7 fullstack server stack |
| dioxus | 0.7 | Stable release (avoid 0.8 alpha for foundations) |
| sqlx | 0.8 | Postgres + rust_decimal + uuid |
| serde / serde_json | 1.x | Standard |
| serde_jcs | 0.1 | RFC 8785 canonicalization |
| sha2 | 0.10 | SHA-256 |
| rust_decimal | 1.36 | Exact money math (no f64 amounts) |
| reqwest | 0.12 | rustls |
| thiserror | 2.x | Error types |
| x402-rs | **not depended yet** | Interface `X402Provider` prepared; wire after `/supported` validation |

## Anchor / Solana (separate workspace)

| Component | Target version | Notes |
|-----------|----------------|-------|
| anchor-lang / anchor-spl | 0.32.1 | Documented Solana 2.1+/2.3 pairing; IDL on stable Rust |
| Solana / Agave CLI | 2.3.x recommended for Anchor 0.32 | Not installed on host |
| Cluster | **devnet only** | Mainnet config rejected by app validation |
| USDC Devnet mint | `4zMMC9srt5Ri5X14GAgXhaHii3GnPAEERYPJgZJDncDU` | Circle official |
| EURC Devnet mint | `HzwqbKZw8HxMN6bF2yFZNrht3c2iXXzpKcFu7uBEDKtr` | Circle official |

## Known incompatibilities / risks

1. **Application workspace ≠ Anchor workspace** — Solana crates conflict with app deps if merged; kept separate (ADR 0002).
2. **Anchor build cannot run** until Solana platform-tools + Anchor CLI are installed.
3. **Dioxus CLI missing** — `cargo check -p agreement_web` validates Rust; full WASM bundle needs `dx`.
4. **x402-rs** exists on crates.io (V2 support) but is not wired as a hard dependency until facilitator probe succeeds in the target environment.
5. **Low C: disk** may fail large `cargo`/platform-tools installs; prefer toolchain installs on E: when possible.

## Communication between workspaces

- Shared concepts via JSON / byte hashes / pubkey strings (see `crates/chain_client`).
- Do not import `anchor-lang` into the application workspace.
