# Backup and Restore

## Manager

`infrastructure::BackupManager` tracks backup records and **refuses** deletion of the last verified restorable backup.

## Targets (development)

- RPO target: ≤ 24h once automated dumps are scheduled
- RTO target: manual restore; not yet production-timed

## Rules

- Never claim a backup is valid without checksum verification
- Never restore onto the primary during tests
- Keep an encrypted local copy independent of the cloud provider when available
- Neon provider snapshots / Upstash Redis backups are complementary, not a substitute for app-level verified dumps
