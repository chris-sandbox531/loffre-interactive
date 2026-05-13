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

## Stratégie de fiabilité

- Timeout dur : 7-8s sur la chaîne Whisper + LLM → Doute par défaut
- JSON malformé ou registre inconnu → Doute
- Micro refusé → Doute (narrativement cohérent : l'IA disparaît)
- Préchargement des 5 branches pendant intro + loop
