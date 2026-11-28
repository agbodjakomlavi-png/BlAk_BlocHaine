# Free Tier Limits (reference)

## Upstash Redis (typical free)

- ~250 MB data
- ~500 000 commands / month
- ~10 GB bandwidth / month

Policy: monitor usage in console; degrade cache features before quota exhaustion; never auto-upgrade.

## Neon

- Stay on free compute/storage quotas of the existing project.
- Do not create extra projects/branches for convenience without need.
- Object Storage: only after confirming free availability + explicit user authorization.

## Supabase

- Existing project only (`wnzlnipfpdqrqlqnlsco`).
- Keep disabled until real DB password + RLS review.
- Do not create paid add-ons.

## CI / GitHub Actions

- Prefer free minutes only; no paid runners.
