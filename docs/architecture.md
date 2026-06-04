# Architecture — L'OFFRE

## Topologie

```
Navigateur
  └── Silero VAD (WASM)          — détection fin de parole
  └── MediaRecorder (webm/opus)  — capture audio
  └── Machine à état JS          — INTRO → QUESTION → LISTENING → CLASSIFYING → BRANCH → END

nginx (VPS)
  ├── / → frontend/index.html    — statique
  └── /api/* → Axum :3000

Axum (backend Rust)
  └── POST /api/classify
        ├── mode=public      → Whisper API + Claude Haiku
        ├── mode=fallback-low → Whisper API + classifieur mots-clés
        ├── mode=fallback-zero → transcript client-side + classifieur mots-clés
        └── mode=offline     → branche aléatoire pondérée

Cloudflare R2
  └── bucket public, custom domain media.*
      ├── intro.mp4, loop.mp4
      └── orgueil.mp4, amour.mp4, doute.mp4, peur.mp4, mefiance.mp4
```

## Réponse /api/classify

```json
{ "branch": "doute", "gender": "female" }
```

- `branch` : orgueil | amour | doute | peur | mefiance
- `gender` : male | female | unknown

## Bouchons de test (stub-apis)

Pour tester la boucle réelle (`mode=public` / `fallback-low`) sans consommer de tokens API,
un serveur-bouchon (`tools/stub-apis/`) imite les API Whisper et Anthropic Messages. Le
backend y est branché via les variables `OPENAI_API_BASE` / `ANTHROPIC_API_BASE` (absentes
en production → vraies URLs).

```
docker compose -f docker-compose.local.yml -f docker-compose.stub.yml up

Navigateur → nginx → backend (MODE=public)
                       │  OPENAI_API_BASE=http://stub-apis:8080
                       │  ANTHROPIC_API_BASE=http://stub-apis:8080
                       ▼
                 stub-apis  (binaire Axum, port 8080)
                   ├── POST /v1/audio/transcriptions  → {"text": ...}     (latence Whisper)
                   ├── POST /v1/messages              → {"content":[...]} (latence Claude)
                   └── POST /__control/next | /reset  ·  GET /__control/state
```

- **Latence aléatoire réaliste** obligatoire (`WHISPER_DELAY_MS`, `CLAUDE_DELAY_MS`).
- **Cas de test précis** via `/__control/next` (files transcript / branche / binaire) ;
  à défaut, transcripts rotatifs + mini classifieur par mots-clés.

Voir `tools/stub-apis/README.md` pour le détail.

## Stratégie de fiabilité

- Timeout dur : 7-8s sur la chaîne Whisper + LLM → Doute par défaut
- JSON malformé ou registre inconnu → Doute
- Micro refusé → Doute (narrativement cohérent : l'IA disparaît)
- Préchargement des 5 branches pendant intro + loop
