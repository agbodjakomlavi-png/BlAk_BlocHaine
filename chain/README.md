# `agreement_escrow` — workspace Anchor

Ce workspace Cargo est séparé du workspace applicatif afin d'isoler les dépendances Solana/Anchor.

## État

- Cible prévue : **Solana Devnet uniquement**.
- Le flux P0 de séquestre USDC SPL classique est implémenté : création/acceptation d'accord, dépôt `TransferChecked`, preuve de livraison, acceptation et libération.
- Les montants on-chain sont des unités atomiques `u64`; Token-2022 est exclu.
- La résolution des litiges et le remboursement ne transfèrent pas encore les fonds et renvoient `NotEnabled`.
- Le programme n'est pas déployé ni validé par des transactions Devnet.
- L'ID dans `declare_id!` et `Anchor.toml` est un placeholder de compilation sans clé de déploiement correspondante. **Ne pas déployer ni envoyer de fonds avec cet ID.**

## Tests Rust

Depuis la racine du dépôt :

```powershell
cargo fmt --manifest-path chain/Cargo.toml -- --check
cargo test --manifest-path chain/programs/agreement_escrow/Cargo.toml --locked
```

Les tests Rust ne valident pas la compilation BPF ni l'exécution sur un validateur.

## Compilation Anchor

Installer Solana CLI et Anchor selon la matrice de compatibilité du projet. Depuis `chain/` :

```powershell
anchor build
```

Le test Anchor (`anchor test`) n'est pas encore prêt : `Anchor.toml` référence un script TypeScript `ts-mocha`, mais le workspace ne contient pas de dossier `chain/tests/` ni de manifeste npm/yarn pour ce harnais. Les assertions Rust disponibles sont exécutées avec `cargo test`; elles ne remplacent pas des tests d'intégration Anchor.

Avant le déploiement Devnet, générer une vraie clé de programme, synchroniser son adresse avec `declare_id!` et `[programs.devnet]` dans `Anchor.toml`, puis vérifier le cluster et les comptes. Ne jamais utiliser une adresse Mainnet.
