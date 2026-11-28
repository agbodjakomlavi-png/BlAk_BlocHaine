# Payment Engine

Interfaces: `OnRampProvider`, `OffRampProvider`, `PaymentProvider`, `PaymentIntent`, `PaymentReconciliation`.

Categories: card, bank, mobile money, digital wallet, stablecoin.

`PartnerRegistry` only registers methods with `verified_docs = true`.

Escrow SPL transfers and x402 micropayments are **out of scope** for this engine.
