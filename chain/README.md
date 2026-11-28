# agreement_escrow (Anchor workspace)

Separate Cargo workspace to isolate Solana/Anchor dependency versions from the application workspace.

- Cluster: **Devnet only** in this phase
- Program placeholder ID: `agEscrow1111111111111111111111111111111111` (replace after `anchor keys list`)
- Fund-moving instructions (`fund_escrow`, `release_funds`, `refund_escrow`) return `NotEnabled` until security review completes

## Build (when Anchor + Solana CLI are installed)

```bash
cd chain
anchor build
anchor test
```
