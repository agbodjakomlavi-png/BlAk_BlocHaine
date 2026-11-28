# ADR 0003 — Reference currency vs settlement asset

## Status

Accepted

## Context

Users think in fiat (ISO 4217); settlement happens in SPL stables (USDC/EURC).

## Decision

Domain models distinguish `Currency` / `Money` (reference) from `SettlementAsset` (mint + decimals). FX quotes bind the pair explicitly. Never trust token symbols alone — verify mints.

## Consequences

Catalog can evolve without program redeploy; mint whitelist enforced on-chain.
