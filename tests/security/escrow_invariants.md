# Escrow security invariants (foundation)

1. `fund_escrow` / `release_funds` / `refund_escrow` return `NotEnabled` until CPI + ATA checks land.
2. No `withdraw_arbitrary` instruction exists.
3. Assets must be registered (`AssetConfig.allowed`).
4. Double funding must eventually map to `AlreadyFunded`.
5. Only Devnet cluster configuration is accepted by the application client.
