# Update Manager

States: `PENDING` → `VALIDATING` → `BACKING_UP` → `MIGRATING` → `DEPLOYING` → `HEALTH_CHECK` → `COMPLETED` | `FAILED` | `ROLLBACK_REQUIRED`

Implemented in `infrastructure::UpdateManager`.

## Important distinctions

- Application rollback ≠ SQL rollback ≠ cancelling a Solana transaction
- Escrow funds remain governed by the on-chain program / Devnet state
- Cache (Redis) must never be the source of payment confirmation
