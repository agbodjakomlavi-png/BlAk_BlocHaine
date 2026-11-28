# Security

## Non-negotiables

- Devnet only in this phase
- Never log or commit secrets / private keys
- AI keys only on server
- Escrow fund CPIs disabled (`NotEnabled`) until reviews pass
- No arbitrary withdraw instruction
- Asset mint whitelist via `AssetConfig`
- Signer, owner, PDA seeds, mint, decimals, token program checks on every sensitive ix
- Double-pay prevention (`AlreadyFunded`)
- Invalid status transitions rejected

## Integrity

SHA-256 over RFC 8785 canonical JSON proves **content integrity**, not legal validity or delivery quality.
Confidential files stay off-chain.
