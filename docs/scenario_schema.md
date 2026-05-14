# Schéma `scenario.json` v4

`scenario.json` est la **source unique de vérité** de la séquence expérientielle. Le player frontend l'interprète pour orchestrer vidéos, interactions, effets visuels et couches audio. Le fichier exemple canonique est `scenario_v4.example.json` à la racine du projet.

---

## Versionnement

| Champ | Valeur attendue |
|-------|-----------------|
| `scenario_version` | `"v4"` |

Le player refuse de démarrer si `scenario_version !== 'v4'`. Les évolutions rétrocompatibles (nouveaux champs optionnels) ne nécessitent pas de changement de version. Un changement de structure rompu nécessite un bump (ex: `"v4.1"`).

---

## Section `sequence`

Tableau ordonné des états. Le player les parcourt en index croissant ; chaque élément est traité jusqu'à complétion avant de passer au suivant (sauf `weather_check`, qui est fire-and-forget avec timeout).

### Types de nœuds

| `type` | Action du player | Flags produits | Phase |
|--------|-----------------|----------------|-------|
| `weather_check` | Géoloc + appel Open-Meteo, monte le canvas particles | `session.weather` | P3 |
| `consent_screen` | Affiche le panneau HTML, demande permission micro | — | P1 |
| `video` | Charge et joue `src`, monte l'overlay clip-pool si configuré | — | P1 |
| `binary_interaction` | Joue `src`, enregistre l'audio, classifie oui/non/ambigu (keywords → LLM fallback) | `session.<session_flag>` | P1 |
| `recording` | Enregistre l'audio principal, appelle `api_endpoint`, parse `{branch, gender}` | `session.branch`, `session.gender` | P1 |
| `conditional_audio` | Évalue `condition`, joue l'audio si vrai | — | P1 |
| `branch_video` | Résout la branche depuis `session.branch`, applique le filtre selon `session.int4_answer`, monte le glitch overlay si configuré | — | P2 |
| `end` | Affiche l'écran de fin | — | P1 |

### Champs communs à tous les nœuds

| Champ | Type | Obligatoire | Description |
|-------|------|-------------|-------------|
| `id` | string | ✓ | Identifiant unique de l'étape |
| `type` | string | ✓ | Discriminant de type (voir tableau ci-dessus) |

### Champs spécifiques à `video`

| Champ | Type | Description |
|-------|------|-------------|
| `src` | string | URL locale du clip (placeholder ou chemin relatif) |
| `r2_key` | string | Clé R2 — le player substitue `${R2_BASE}/${r2_key}` si `R2_BASE` est défini |
| `loop` | bool | Lecture en boucle |
| `css_filter` | string\|null | Valeur CSS `filter` appliquée à `<video>` |
| `weather_variants` | object\|null | Map `state → src` pour surcharger `src` selon `session.weather` |
| `pool_overlay` | string\|null | ID de pool (`"pool_a"` ou `"pool_b"`) à afficher en overlay |
| `bascule_audio_timecode_s` | number\|null | Timecode (secondes) déclenchant la transition audio wide→intimate (nœud `bascule` uniquement) |
| `preload_next` | string[] | IDs des prochains nœuds à précharger pendant la lecture courante |

### Champs spécifiques à `binary_interaction`

| Champ | Type | Description |
|-------|------|-------------|
| `src` | string | Clip vidéo de l'interaction |
| `r2_key` | string | Clé R2 |
| `session_flag` | string | Nom du drapeau session où stocker le résultat (`"yes"`, `"no"`, `"ambiguous"`) |
| `vad` | object | Paramètres VAD : `silence_threshold`, `silence_duration_ms`, `max_duration_ms` |
| `llm_fallback` | object | Activé si `enabled: true` — appel Claude avec `prompt` ({transcript} interpolé) |
| `on_error_default` | `"yes"\|"no"` | Valeur utilisée si l'interaction échoue complètement |
| `on_yes_pool_overlay` | string\|null | Pool à activer si la réponse est `"yes"` (ex: `"pool_a"` pour INT-2) |
| `preload_next` | string[] | Préchargement anticipé |

### Champs spécifiques à `recording`

| Champ | Type | Description |
|-------|------|-------------|
| `api_endpoint` | string | Endpoint POST de classification (ex: `"/api/classify"`) |
| `timeout_ms` | number | Délai avant fallback |
| `session_branch_flag` | string | Nom du drapeau pour la branche |
| `session_gender_flag` | string | Nom du drapeau pour le genre |
| `on_error_defaults` | object | `{branch, gender}` utilisés en cas d'échec |

### Champs spécifiques à `conditional_audio`

| Champ | Type | Description |
|-------|------|-------------|
| `src` | string | Fichier audio |
| `r2_key` | string | Clé R2 |
| `condition` | object | `{flag, operator, value}` — seul `"equals"` est supporté en v4 |

### Champs spécifiques à `branch_video`

| Champ | Type | Description |
|-------|------|-------------|
| `branches_ref` | `"branches"` | Référence à la section `branches` du schéma |
| `glitch_overlay_enabled_for` | string[] | Liste de branches où activer le canvas glitch |

---

## Section `branches`

Cinq entrées (`orgueil`, `amour`, `doute`, `peur`, `mefiance`). Résolues au moment du nœud `branch_video` via `session.branch`.

| Champ | Type | Description |
|-------|------|-------------|
| `src` | string | URL locale du clip de branche |
| `r2_key` | string | Clé R2 |
| `filter` | string | Valeur CSS `filter` appliquée à `<video>` (défaut) |
| `filter_int4_no` | string | Valeur CSS `filter` si `session.int4_answer === "no"` (variante froide) |
| `glitch` | object\|null | Paramètres du canvas glitch overlay (voir ci-dessous) |
| `audio_outro` | object\|null | Couche audio spatiale en fin de branche (voir ci-dessous) |

### Sous-objet `glitch`

| Champ | Type | Description |
|-------|------|-------------|
| `enabled` | bool | Active le canvas |
| `interval_s` | number | Intervalle moyen entre glitches (secondes) |
| `duration_frames` | number | Durée du glitch en frames |
| `intensity` | float | Amplitude du bruit (0–1) |
| `color_shift_px` | number | Décalage RGB en pixels |
| `probability_per_frame` | float | Probabilité par frame de déclencher un glitch |

### Sous-objet `audio_outro`

| Champ | Type | Description |
|-------|------|-------------|
| `spatial_profile` | `"wide"\|"intimate"` | Profil cible |
| `gain_fade` | bool | Réduit progressivement le gain |
| `hpf_freq_hz` | number\|null | Fréquence de coupure filtre passe-haut (effet "distanciation") |
| `fade_duration_ms` | number | Durée du fondu en ms |

---

## Section `clip_pools`

Deux pools (`pool_a`, `pool_b`) d'overlays semi-transparents diffusés pendant le nœud `question`.

Le player sélectionne le pool selon `session.int2_answer` :
- `"yes"` → `pool_a` ("visions futures")
- `"no"` → `pool_b` ("fragments mémoire")

| Champ | Type | Description |
|-------|------|-------------|
| `label` | string | Description humaine |
| `blend_mode` | string | Valeur CSS `mix-blend-mode` de l'overlay |
| `opacity` | float | Opacité de l'overlay (0–1) |
| `fade_ms` | number | Durée du fondu entrée/sortie en ms |
| `loop` | bool | Boucle sur le clip courant avant de passer au suivant |
| `shuffle` | bool | Mélange aléatoire de l'ordre des clips |
| `clips` | array | Tableau de `{src, r2_key}` |

---

## Section `weather`

Pilote le nœud `weather_check` (Phase 3).

### `provider`

| Champ | Type | Description |
|-------|------|-------------|
| `name` | string | `"open-meteo"` |
| `url_template` | string | URL avec `{lat}` et `{lon}` à substituer |
| `timeout_ms` | number | Délai avant fallback `neutral` |

### `geoloc`

| Champ | Type | Description |
|-------|------|-------------|
| `enabled` | bool | Active l'appel `navigator.geolocation` |
| `timeout_ms` | number | Délai de la géolocalisation native |
| `fallback_coords` | object | `{lat, lon, label}` — utilisé si géoloc échoue |

### `wmo_mapping`

| Champ | Type | Description |
|-------|------|-------------|
| `rules` | array | Tableau de `{codes: number[], state: string}`, évalué en ordre, premier match gagne |
| `default_state` | string | État si aucune règle ne correspond (toujours `"neutral"`) |

### `particle_configs`

Un objet par état météo (`rain`, `snow`, `fog`, `sun`, `neutral`).

| Champ | Type | Description |
|-------|------|-------------|
| `count` | number | Nombre de particules simultanées |
| `speed_y` | float | Vitesse verticale px/frame à 60fps (négatif = montée) |
| `wind_x` | float | Dérive horizontale px/frame |
| `size_range` | [number, number] | Rayon min/max en px |
| `color` | string | Couleur CSS |
| `opacity` | float | Alpha global du canvas |
| `fade_in_ms` | number | Durée du fondu entrée |
| `fade_out_ms` | number | Durée du fondu sortie (au nœud `bascule`) |

---

## Section `audio`

Pilote la spatialisation Web Audio API (Phase 4).

### `profiles`

Deux profils nommés : `wide` (début de l'expérience) et `intimate` (après la bascule).

| Champ | Type | Description |
|-------|------|-------------|
| `pan_x`, `pan_y`, `pan_z` | float | Position du `PannerNode` |
| `reverb_ir_src` | string\|null | Chemin vers le buffer d'impulsion pour `ConvolverNode` (null = pas de reverb) |
| `reverb_wet` | float | Mix wet du reverb (0–1) |
| `transition_ms` | number | Durée de la transition vers ce profil |

| Champ racine | Description |
|-------------|-------------|
| `transition_trigger` | ID du nœud `sequence` qui déclenche la transition (`"bascule"`) |
| `transition_target_profile` | Profil cible après la bascule (`"intimate"`) |

---

## Section `binary_keywords`

Partagée entre le classifier client-side (tous modes) et le backend Rust (mode `fallback-low`).

| Champ | Type | Description |
|-------|------|-------------|
| `normalization` | string | `"nfd_strip_accents_lowercase"` — NFD + suppression diacritiques + minuscules |
| `positive` | string[] | Mots/expressions déclenchant `"yes"` |
| `negative` | string[] | Mots/expressions déclenchant `"no"` |
| `ambiguity_threshold` | number | Différence minimale de score pour trancher (0 = tout match suffit) |

**Algorithme de classification :**
1. Normaliser la transcription.
2. Tokeniser par espaces et ponctuation.
3. Compter `pos_count` et `neg_count`.
4. Si `pos_count > neg_count + threshold` → `"yes"`.
5. Si `neg_count >= pos_count + threshold && neg_count > 0` → `"no"`.
6. Sinon → `"ambiguous"` (déclenche le LLM fallback si activé dans le nœud).

---

## Section `preload_strategy`

| Champ | Type | Description |
|-------|------|-------------|
| `eager_on_consent` | string[] | IDs préchargés immédiatement après le consentement |
| `lazy_on_sequence_entry` | string[] | IDs préchargés à l'entrée dans le nœud précédent |
| `branch_preload_trigger` | string | ID du nœud qui déclenche le préchargement des 5 branches + beat |

---

## Section `fallbacks`

Contrat de fiabilité : l'expérience ne plante jamais.

| Clé | Description |
|-----|-------------|
| `mic_denied` | Micro refusé → branche `doute`, genre `unknown` |
| `classify_timeout` | Timeout API → branche `doute`, genre `unknown` |
| `video_error` | 1 retry, puis skip au nœud suivant |
| `binary_interaction_error` | Utilise `on_error_default` du nœud |
| `weather_error` | État météo `neutral` silencieusement |

---

## Section `debug`

Tous les champs sont `null` en production. Permettent de forcer l'état de la session sans repasser par toute la chaîne (équivalent des params URL `?branch=&gender=` en v1).

| Champ | Type | Description |
|-------|------|-------------|
| `force_branch` | string\|null | Force `session.branch` |
| `force_gender` | string\|null | Force `session.gender` |
| `force_weather_state` | string\|null | Force `session.weather` |
| `force_int1_answer` | `"yes"\|"no"\|null` | Force `session.int1_answer` |
| `force_int2_answer` | `"yes"\|"no"\|null` | Force `session.int2_answer` |
| `force_int4_answer` | `"yes"\|"no"\|null` | Force `session.int4_answer` |
| `log_level` | `"debug"\|"info"\|"warn"\|"error"` | Verbosité console |

---

## Exemple de session

```
session.weather    = "rain"         ← weather_check
session.int1_answer = "yes"         ← int_1
session.int2_answer = "no"          ← int_2   → overlay pool_b pendant question
session.branch     = "peur"         ← listening → /api/classify
session.gender     = "female"       ← listening → beat joué
session.int4_answer = "no"          ← int_4   → filtre filter_int4_no sur peur
```

Résultat : clip `peur.mp4` avec filtre froid, glitch canvas actif, beat_f.mp3 joué, overlay pool_b pendant la question, particles pluie pendant l'intro.
