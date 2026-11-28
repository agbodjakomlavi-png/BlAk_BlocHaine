# Agreement Platform

Infrastructure internationale d'accords numériques, de séquestre on-chain (Solana Devnet) et de règlements multidevises.

> **Phase actuelle : fondations.** Les modules sont initialisés, compilables côté workspace applicatif, et extensibles. Les mouvements de fonds on-chain ne sont **pas** activés.

## Architecture (4 moteurs)

1. **Agreement Engine** — création / versioning / acceptation
2. **Integrity Engine** — RFC 8785 + SHA-256
3. **Global Settlement Engine** — devises, FX, escrow Solana
4. **Agent Payment Interface** — x402 V2 (micropaiements API, séparé de l'escrow)

## Stack

**Langage unique du produit : Rust.** Pas de backend Python / Node / JavaScript applicatif.

| Couche | Techno |
|--------|--------|
| Langage | Rust stable |
| API | Axum + Tokio + SQLx |
| UI | Dioxus (WASM) |
| DB | PostgreSQL 16 |
| Chain | Anchor program `agreement_escrow` (workspace séparé) |
| Actifs Devnet | USDC, EURC (mints Circle officiels) |

## Démarrage rapide

```bash
# DB locale
docker compose up -d

# Copier l'env
cp .env.example .env

# Workspace applicatif
cargo fmt --all
cargo check
cargo test
cargo clippy --workspace --all-targets -- -D warnings

# API
cargo run -p agreement_api

# Frontend (nécessite dioxus-cli)
# cargo install dioxus-cli --locked
# cd apps/web && dx serve
```

## Workspaces

- **Applicatif** : `Cargo.toml` à la racine
- **Anchor** : `chain/Cargo.toml` (exclu du workspace racine)

## Équipe

Voir [docs/TEAM_RESPONSIBILITIES.md](docs/TEAM_RESPONSIBILITIES.md).

## Documentation

- [Architecture](docs/ARCHITECTURE.md)
- [Développement](docs/DEVELOPMENT.md)
- [Sécurité](docs/SECURITY.md)
- [Smart contract](docs/SMART_CONTRACT.md)
- [API](docs/API.md)
- [Compatibilité](docs/COMPATIBILITY_MATRIX.md)
- [Rapport d'initialisation](docs/INITIALIZATION_REPORT.md)
