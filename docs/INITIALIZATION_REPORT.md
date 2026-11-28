# Initialization Report — Agreement Platform

**Date:** 2026-11-28  
**Phase:** Foundations (scaffolding)  
**Cluster:** Solana Devnet only

## 1. Files created

Approximately **160+ source/config/doc files** under the monorepo root (excluding `target/`).

Key trees:

- `apps/api` — Axum API
- `apps/web` — Dioxus WASM UI
- `crates/*` — 11 shared crates
- `chain/programs/agreement_escrow` — Anchor program (separate workspace)
- `workers/*` — 3 worker binaries (scaffold)
- `migrations/` — 13 SQL migrations
- `docs/` — architecture, security, ADR, compatibility, team
- `.github/workflows/ci.yml`
- `docker-compose.yml`, `.env.example`, `rust-toolchain.toml`, `README.md`

## 2. Modules initialized

| Module | Status |
|--------|--------|
| Domain models | Implemented + unit tests |
| Agreement Engine (`application`) | create/structure/accept/version + tests |
| Integrity Engine | RFC 8785 + SHA-256 + deterministic tests |
| Currency Engine | Bootstrap catalog + SIX JSON importer interface |
| FX Engine | `FxProvider` + Mock (refuses invented rates) |
| AI Engine | Mock / OpenAI-compatible / Custom HTTP traits |
| Payment Engine | Provider interfaces + partner registry |
| x402 Adapter | `X402Provider` + PayAI facilitator client (probe `/supported`) |
| Chain client | Devnet mint validation |
| Wallet adapter | `NullWalletAdapter` (no fake connected state) |
| Infrastructure | SQLx Postgres connect/ping |
| Axum API | Health/ready + v1 routes (provisional where needed) |
| Dioxus web | 11 pages + layout + language/network badges |
| Anchor escrow | Accounts, PDAs, instructions; fund CPIs **disabled** |

## 3. Dependencies chosen

**Application workspace:** Tokio 1.43, Axum 0.8, Dioxus 0.7, SQLx 0.8, Serde 1, serde_jcs 0.4, sha2 0.10, rust_decimal 1.36+, reqwest 0.12 (rustls), thiserror 2, uuid 1, chrono 0.4, tower-http 0.6.

**Anchor workspace (isolated):** `anchor-lang` / `anchor-spl` **0.32.1**.

**Not hard-wired yet:** `x402-rs` (available on crates.io with V2; interface prepared first).

## 4. Versions verified (host audit)

| Tool | Result |
|------|--------|
| rustc / cargo | 1.100.0 |
| wasm32-unknown-unknown | Installed during init |
| Docker / Compose | 29.4.0 / v5.1.2 |
| Git | 2.53.0 |
| Node | v24.14.1 |
| Solana CLI | **Not installed** |
| Anchor CLI / AVM | **Not installed** |
| dioxus-cli (`dx`) | **Not installed** |
| psql | **Not installed** (Postgres via Docker image) |

Official Devnet mints (Circle docs):

- USDC: `4zMMC9srt5Ri5X14GAgXhaHii3GnPAEERYPJgZJDncDU`
- EURC: `HzwqbKZw8HxMN6bF2yFZNrht3c2iXXzpKcFu7uBEDKtr`

## 5. Commands executed

```text
rustup target add wasm32-unknown-unknown
cargo fmt --all
cargo check --workspace
cargo test --workspace
cargo clippy --workspace --all-targets -- -D warnings
cargo check -p agreement_web --target wasm32-unknown-unknown
git init
```

Stack applicatif : **Rust uniquement** (Axum, Dioxus, SQLx, Anchor). Aucun runtime Python dans le produit.

`anchor build` / `dx build` **not executed** (CLIs absent).

## 6. Compilation results

| Target | Result |
|--------|--------|
| Application workspace `cargo check` | **OK** |
| `agreement_web` wasm32 | **OK** |
| Clippy `-D warnings` | **OK** |
| Anchor program | **Not compiled** (Solana/Anchor tooling missing) |

## 7. Test results

`cargo test --workspace` → **exit 0**.

Notable suites:

- `domain` — money + status transitions
- `integrity_engine` — 4 deterministic hash/canonicalize tests
- `currency_engine` — bootstrap catalog
- `fx_engine` — fee bps
- `ai_engine` — rejects numeric amount invention
- `application` — create/structure agreement

Total unit tests observed across crates: **13 passed**, 0 failed.

## 8. Remaining errors / gaps

1. Solana CLI + Anchor CLI not installed → no `anchor build` / Devnet deploy / IDL generation.
2. dioxus-cli missing → no `dx serve` / production WASM bundle via CLI (crate still typechecks for wasm32).
3. PostgreSQL not running during init → API degraded mode without DB (expected).
4. Escrow fund/release/refund instructions return `NotEnabled` by design.
5. Program ID is a **placeholder** until keys are generated with Anchor.
6. Host disk on `C:` is low (~5 GB free); prefer keeping `CARGO_HOME`/toolchains on `E:` if installing Solana platform-tools.

## 9. Missing dependencies / tools to install next

1. Solana/Agave CLI compatible with Anchor 0.32.x (see `docs/COMPATIBILITY_MATRIX.md`)
2. Anchor CLI 0.32.1 via `avm`
3. `cargo install dioxus-cli --locked`
4. `docker compose up -d` then apply `migrations/`
5. Optional: wire `x402-rs` / `x402-axum` after successful PayAI `/supported` probe

## 10. Next implementation tasks

### Merveille
- Install Solana + Anchor; replace placeholder program ID
- Implement vault ATA + token CPI for fund/release/refund with full security checks
- LiteSVM / Anchor rejection tests (unauthorized, double fund, bad mint)

### Delson
- Persist agreements via SQLx repositories
- Wire auth middleware + rate limiting
- Enable real AI/FX providers behind config (still never invent amounts/rates)
- `dx serve` frontend polish + API client

### Joseph
- Full SIX/ISO catalog import validation
- Document verified payment partners before registry activation
- Confirm x402 Solana Devnet support via facilitator `/supported`

### Jo
- Pitch deck from `README` + architecture docs; clearly label foundations vs production-ready escrow

---

**Verdict:** Real, coherent, compilable foundations delivered. Financial movement on-chain is intentionally not enabled.
