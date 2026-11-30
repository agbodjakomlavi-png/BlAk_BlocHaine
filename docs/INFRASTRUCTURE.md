# Infrastructure — Agreement Platform

## Services

| Service | Rôle | État attendu |
|---------|------|--------------|
| Neon Postgres (`Sollana`) | Base métier principale (SQLx) | Connecté via `DATABASE_URL` poolée |
| Upstash Redis | Cache / sessions / rate-limit temporaires | Connecté via `REDIS_URL` (`rediss://`) |
| Supabase | Adaptateur optionnel | `SUPABASE_ENABLED=false` tant que le mot de passe DB n’est pas fourni |
| Neon Object Storage | Documents privés | `NEON_STORAGE_ENABLED=false` jusqu’à provision autorisé |
| Solana Devnet | Vérité des fonds escrow | RPC public Devnet |

## Managers Rust (`crates/infrastructure`)

- `database_manager` — pool, ping, identité de base, health
- `redis_manager` — PING/SET/GET/DEL exact/INCR, clé diagnostic `agreement-platform:setup-check`
- `supabase_adapter` — flags + health, pas d’écriture financière
- `storage_manager` — checksum SHA-256, statut CONFIGURATION_REQUIRED si non provisionné
- `backup_manager` — historique / refus de supprimer la dernière sauvegarde vérifiée
- `update_manager` — états PENDING…COMPLETED / ROLLBACK_REQUIRED
- `health` — agrégation des dépendances sans secrets

## Redis namespaces

- `agreement-platform:cache:`
- `agreement-platform:session:`
- `agreement-platform:rate-limit:`
- `agreement-platform:lock:`
- `agreement-platform:health:`

Rate-limit si Redis down : **FAIL_CLOSED** (ne pas contourner les protections).

## Free tier (référence)

Voir `docs/FREE_TIER_LIMITS.md`. Aucune montée automatique vers une offre payante.
