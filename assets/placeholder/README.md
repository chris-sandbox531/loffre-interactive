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

Les médias sont soumis au droit d'auteur (© 2Z1T Conseil — tous droits réservés).
Le code du projet est sous licence MIT.
