# ADR 0002 — Separate Anchor workspace

## Status

Accepted

## Context

Solana/Anchor dependency graphs conflict with application crates (Axum, SQLx, Dioxus).

## Decision

Keep `chain/` as its own Cargo workspace excluded from the root workspace. Communicate via `chain_client` using strings/bytes/JSON.

## Consequences

Independent version upgrades; duplicate types must be mapped explicitly.
