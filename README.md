# L'Offre — interactive

Expérience web interactive : court-métrage + question vocale + fin choisie par IA.

## Lancer la stack

```bash
docker compose up          # mode offline (pas de clé API requise)
MODE=public docker compose up  # mode complet (Whisper + Claude Haiku)
```

## Paramètres URL

Des paramètres de requête permettent de forcer le résultat sans passer par l'IA — utile pour les démos et les tests.

**Dès qu'un paramètre est présent, toute l'IA est désactivée** (pas d'enregistrement, pas d'appel Whisper ni Claude).

| Paramètre | Valeurs acceptées | Défaut si absent |
|---|---|---|
| `branch` | `orgueil` `amour` `doute` `peur` `mefiance` | `doute` |
| `gender` | `homme` `femme` (ou toute autre chaîne) | `unknown` |

**Exemples :**

```
https://example.com/?branch=orgueil
https://example.com/?branch=peur&gender=femme
https://example.com/?gender=homme          ← branch → doute par défaut
https://example.com/                       ← comportement standard (IA activée)
```

## Modes de fonctionnement

Piloté par la variable d'env `MODE` :

| Mode | Whisper | Classifieur | Coût/session |
|---|---|---|---|
| `public` | API OpenAI | Claude Haiku | ~0,0015 $ |
| `fallback-low` | API OpenAI | mots-clés local | ~0,001 $ |
| `fallback-zero` | whisper.cpp WASM | mots-clés local | 0 |
| `offline` | aucun | aléatoire pondéré | 0 |
