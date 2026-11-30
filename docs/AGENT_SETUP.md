# Agent Setup — Neon & Upstash (Cursor)

Ces outils aident l’agent Cursor. Ils **ne remplacent pas** `DATABASE_URL` / `REDIS_URL` utilisés par le backend Rust.

## Distinction obligatoire

| Couche | Rôle |
|--------|------|
| Neon CLI / Skills / MCP | Gestion du compte Neon depuis Cursor |
| Upstash CLI / Skills / MCP | Gestion du compte Upstash depuis Cursor |
| `DATABASE_URL` | Connexion SQLx de Agreement Platform → Neon Postgres |
| `REDIS_URL` | Connexion Redis Tokio de Agreement Platform → Upstash |

## Upstash Console — que faire sur https://console.upstash.com/home ?

1. Ouvrir la base Redis **existante** `sincere-turtle-41507` (ne pas en créer une seconde).
2. Rester sur le **forfait gratuit** (pas de carte, pas de Pay As You Go).
3. Après renouvellement de token : copier l’URL TCP/TLS (et éventuellement REST URL/token) vers le `.env` local uniquement.
4. Surveiller mémoire / commandes / bande passante.
5. Ne jamais coller les secrets dans le chat.

Pour brancher l’agent Cursor (MCP/Skills) :

```bash
npx upstash
```

Choisir Cursor, puis terminer l’OAuth dans le navigateur.

## Neon Agent Setup

Prérequis : Node.js ≥ 22.20 (vérifié : v24.x OK).

```bash
npm install -g neon@latest
neon login
neon plugins --global --agent cursor -y
# fallback si plugins non supportés :
# neon skills -y --global --agent cursor
# neon mcp -y --agent cursor
```

Puis redémarrer Cursor. Authentifier le MCP Neon dans la session si demandé.

### Object Storage

- Région projet : `aws-us-east-2` (prise en charge).
- Bucket proposé : `agreement-documents` (privé).
- **Ne pas** exécuter `neon config add bucket` / `neon deploy` sans confirmation du forfait gratuit + autorisation explicite.

## Politique

- Aucun secret dans les logs, commits ou docs.
- Aucune ressource payante.
- Aucun nouveau projet Neon / nouvelle base Redis sans besoin prouvé.
