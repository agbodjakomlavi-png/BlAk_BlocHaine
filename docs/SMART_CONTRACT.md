# Smart Contract — agreement_escrow

## Accounts

- `PlatformConfig` (seed: `config`)
- `AssetConfig` (seed: `asset` + mint)
- `AgreementAccount` (seed: `agreement` + client + agreement_id)
- `VaultAuthority` (seed: `vault_authority` + agreement) — prepared

## Instructions

Initialized: config, asset registration, agreement init/accept, delivery, dispute paths.
**Disabled until safe:** `fund_escrow`, `release_funds`, `refund_escrow`.

## Program ID

Placeholder `agEscrow1111111111111111111111111111111111` — replace after keygen on a machine with Anchor installed.
