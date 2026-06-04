# stub-apis — bouchons Whisper & Claude

Serveur HTTP léger (Axum) qui **imite les API OpenAI Whisper et Anthropic Messages**.
Il permet de tester la boucle complète de L'OFFRE (frontend → backend → transcription →
classification → branche) **sans consommer de tokens**, avec une **latence aléatoire
réaliste** et la possibilité de **scripter des cas de test précis**.

Un seul binaire sert les deux API : le backend y est branché en pointant
`OPENAI_API_BASE` et `ANTHROPIC_API_BASE` vers ce serveur.

## Endpoints

### API imitées (consommées par le backend)

| Méthode | Route | Réponse |
|---|---|---|
| `POST` | `/v1/audio/transcriptions` | `{ "text": "..." }` (format Whisper) |
| `POST` | `/v1/messages` | `{ "content": [{ "text": "..." }], ... }` (format Anthropic) |

`/v1/messages` distingue automatiquement la **question ouverte** (renvoie une branche :
`orgueil`/`amour`/`doute`/`peur`/`mefiance`) de la **classification binaire** (renvoie
`oui`/`non`/`ambigu`) d'après le prompt reçu.

### Contrôle des cas de test

| Méthode | Route | Effet |
|---|---|---|
| `POST` | `/__control/next` | Met en file la prochaine réponse de chaque service fourni |
| `POST` | `/__control/reset` | Vide les trois files |
| `GET` | `/__control/state` | Renvoie l'état courant des files et des latences |

Corps de `/__control/next` (tous les champs optionnels) :

```json
{ "transcript": "j'ai peur d'être remplacé", "branch": "peur", "binary": "oui" }
```

Chaque champ fourni est poussé dans sa file FIFO respective (`whisper_queue`,
`branch_queue`, `binary_queue`). Files **indépendantes** : on peut piloter Whisper et
Claude séparément. Quand une file est vide, le bouchon retombe sur un comportement par
défaut intelligent :

- **Whisper** : transcripts par défaut parcourus en rotation (un par registre) ;
- **Claude** : mini classifieur par mots-clés appliqué sur le transcript du prompt
  (branche par défaut `doute`, binaire par défaut `ambigu`).

## Variables d'environnement

| Variable | Défaut | Rôle |
|---|---|---|
| `STUB_PORT` | `8080` | Port d'écoute |
| `WHISPER_DELAY_MS` | `800-2500` | Plage de latence Whisper (ms), format `min-max` |
| `CLAUDE_DELAY_MS` | `400-1200` | Plage de latence Claude (ms), format `min-max` |

## Lancer

### En local (cargo)

```bash
cargo run -p stub-apis            # depuis tools/stub-apis/, ou avec --manifest-path
```

### Boucle complète (script)

Depuis la racine du dépôt, le plus simple :

```bash
make dev-stub                          # avant-plan (Ctrl-C pour arrêter)
# ou directement :
scripts/dev-stub.sh                     # avant-plan
scripts/dev-stub.sh -d                  # détaché, attend la disponibilité
scripts/dev-stub.sh -d --branch peur    # détaché + force la prochaine fin
scripts/dev-stub.sh --down              # arrête la stack
```

Le script génère les placeholders manquants, lance la stack en `MODE=public` et affiche
les URLs utiles.

### Boucle complète (docker compose à la main)

```bash
docker compose -f docker-compose.local.yml -f docker-compose.stub.yml up --build
```

- Frontend (via nginx) : <http://localhost:8080/>
- Bouchon (pour `/__control`) : <http://localhost:8090/>

## Exemple : forcer la fin « méfiance »

```bash
# 1. scripter la prochaine session
curl -X POST localhost:8090/__control/next \
     -H 'content-type: application/json' \
     -d '{"branch":"mefiance"}'

# 2. jouer une session normale dans le navigateur → la fin « méfiance » est servie
```

## Déploiement autonome

Le crate ne dépend ni de `reqwest`, ni de `ffmpeg`, ni de `pitch-detection` : l'image
Docker est minimale et peut être déployée seule sur un serveur distant, puis ciblée par
n'importe quel backend via `OPENAI_API_BASE` / `ANTHROPIC_API_BASE`.
