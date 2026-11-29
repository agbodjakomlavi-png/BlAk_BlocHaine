# Agreement Platform

Plateforme de fondation pour les accords numériques, le séquestre Solana Devnet et les règlements multidevises. Le dépôt contient un workspace Rust applicatif, une API Axum, une interface Dioxus et un workspace Anchor séparé.

> **État : fondations / P0 en développement.** Les instructions Anchor de dépôt et de libération sont implémentées et les tests Rust passent. Le programme n'est pas déployé ni validé par des transactions Devnet. Son ID actuel est un placeholder de compilation : ne pas l'utiliser pour déployer ou recevoir des fonds. La résolution des litiges et le remboursement restent désactivés.

## Architecture

1. **Agreement Engine** — création et cycle de vie des accords
2. **Integrity Engine** — sérialisation canonique RFC 8785 et SHA-256
3. **Settlement Engines** — devises, FX et intégrations de paiement
4. **Agent Payment Interface** — adaptateur x402 V2, séparé du séquestre

| Couche | Technologie |
|---|---|
| Langage | Rust |
| API | Axum, Tokio, SQLx |
| Interface | Dioxus (WebAssembly) |
| Base de données | PostgreSQL 16 |
| Programme on-chain | Anchor, workspace `chain/` séparé |
| Séquestre P0 | SPL Token classique, USDC Devnet uniquement |

Les montants du programme on-chain sont des entiers atomiques `u64`. Le programme exclut Token-2022 et Mainnet.

## Prérequis

- Rust (toolchain du dépôt : `rust-toolchain.toml`)
- Docker, si PostgreSQL local est nécessaire
- `dioxus-cli` pour servir l'interface web
- Solana CLI et Anchor pour compiler ou tester localement le programme on-chain

## Démarrage de l'API

Depuis la racine du dépôt :

```powershell
Copy-Item .env.example .env
docker compose up -d
cargo run -p agreement_api
```

L'API écoute par défaut sur `http://localhost:8080`. PostgreSQL est facultatif au démarrage : sans base accessible, l'API fonctionne en mode dégradé. Les migrations SQL de `migrations/` doivent être appliquées pour les fonctions qui nécessitent la persistance.

Vérifications du workspace applicatif :

```powershell
cargo fmt --all -- --check
cargo check --workspace
cargo test --workspace
```

## Interface web

Installer `dioxus-cli` conformément à sa documentation, puis depuis la racine :

```powershell
Set-Location apps/web
dx serve
```

Le serveur Dioxus affiche l'adresse locale dans le terminal.

## Programme Anchor

Le programme se trouve dans `chain/programs/agreement_escrow/`, hors du workspace applicatif.

```powershell
cargo fmt --manifest-path chain/Cargo.toml -- --check
cargo test --manifest-path chain/programs/agreement_escrow/Cargo.toml --locked
```

Ces tests Rust ne remplacent ni `anchor build`, ni des tests d'intégration, ni une validation Devnet. Le harnais `anchor test` n'est pas encore configuré. Avant tout déploiement, générer une vraie clé de programme, synchroniser son ID dans `declare_id!` et `chain/Anchor.toml`, installer/configurer Solana CLI et Anchor, puis faire vérifier la configuration et les comptes sur Devnet. Ne jamais réutiliser une adresse Mainnet.

## Workspaces et documentation

- Workspace Rust applicatif : `Cargo.toml` à la racine
- Workspace Anchor : `chain/Cargo.toml`
- Développement : [docs/DEVELOPMENT.md](docs/DEVELOPMENT.md)
- Architecture : [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md)
- Contrat : [docs/SMART_CONTRACT.md](docs/SMART_CONTRACT.md)
- Sécurité : [docs/SECURITY.md](docs/SECURITY.md)
- Recherche technique : [docs/research/](docs/research/)
