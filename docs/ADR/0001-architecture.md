# ADR 0001 — Modular engine architecture

## Status

Accepted

## Context

The platform combines agreements, cryptographic integrity, multidevice settlement, and agent API payments.

## Decision

Split into Agreement, Integrity, Global Settlement, and Agent Payment (x402) engines with an Axum orchestrator and a separate Anchor escrow authority.

## Consequences

Clear testing boundaries; prevents mixing escrow value transfer with API micropayments.
