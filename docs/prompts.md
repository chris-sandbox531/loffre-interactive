# Prompts LLM — L'OFFRE

## Classification de registre (Claude Haiku)

Utilisé en mode `public`. Le prompt est intentionnellement minimal pour maximiser la vitesse et minimiser le coût (Haiku, max_tokens=10).

```
Classifie ce texte en UN SEUL registre parmi : orgueil, amour, doute, peur, mefiance.
Réponds uniquement avec le mot en minuscules, rien d'autre.

Texte : {transcript}
```

**Registres et leur sens dans l'œuvre :**

| Registre | Description |
|---|---|
| `orgueil` | Affirmation de soi, supériorité, fierté, réussite personnelle |
| `amour` | Attachement à l'autre, empathie, désir de connexion |
| `doute` | Incertitude, hésitation, ambivalence — branche fallback |
| `peur` | Angoisse, vulnérabilité, crainte |
| `mefiance` | Suspicion, rejet, sentiment d'être manipulé |

**Parsing de la réponse :**
- Lowercase + trim avant comparaison
- Toute valeur inconnue → `doute`
- Délai > 5s → `doute`

## Validation croisée (mode public)

En mode `public`, la réponse Claude est comparée au classifieur local par mots-clés.  
Les désaccords sont loggués (stdout) pour analyse post-mortem et amélioration du classifieur.
