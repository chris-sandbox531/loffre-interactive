# Placeholder assets

Ce dossier contient des vidéos courtes de substitution pour le mode `offline`.

En production, les vraies vidéos sont hébergées sur Cloudflare R2.
Pour les télécharger localement (une fois les accès configurés) :

```bash
make download-assets
```

## Fichiers attendus

| Fichier | Description |
|---|---|
| `intro.mp4` | Vidéo d'introduction (~30s) |
| `loop.mp4` | Boucle d'attente pendant l'écoute |
| `orgueil.mp4` | Fin — registre Orgueil |
| `amour.mp4` | Fin — registre Amour |
| `doute.mp4` | Fin — registre Doute (fallback par défaut) |
| `peur.mp4` | Fin — registre Peur |
| `mefiance.mp4` | Fin — registre Méfiance |
| `beat_f.mp3` | Beat joué avant la branche (voix féminine) |

> Note : `loop.mp4` embarque directement le drone d'ambiance subliminal (-48 dB), monté dans la piste audio du clip. Aucun fichier drone séparé n'est nécessaire.

## Murmures de mémoire

Couche audio jouée sur silence pendant la boucle d'attente — 5 voix **différentes** (Library ElevenLabs), normalisées à -30 dB, LPF ~4 kHz + reverb « souvenir » courte bakécisés dans le fichier. Les placeholders muets (`murmur_or/am/do/pe/me.mp3`) sont commités ici (`assets/placeholder/`) pour le mode offline ; les vrais fichiers qualité prod vivent dans `assets/audio/` (gitignoré) et à la racine du bucket R2 en production.

**Contenu texte, voix, génération et implémentation : voir [`docs/murmures.md`](../../docs/murmures.md).**

Les médias sont soumis au droit d'auteur (© 2Z1T Conseil — tous droits réservés).
Le code du projet est sous licence MIT.
