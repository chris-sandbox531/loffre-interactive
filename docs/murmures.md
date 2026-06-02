# Murmures de mémoire — descriptif de génération (v6)

Couche audio intrusive jouée **sur silence** pendant la boucle d'attente
(`LOOP-01` / `loop.mp4`), après que la bascule a posé la question :

> **« Et toi, qu'est-ce que tu en attends ? »**
> (« en » = l'IA dans son avenir et son déploiement, par extension les nouvelles technologies)

Les murmures ne sont **pas** la voix de l'IA : ce sont 5 fragments chuchotés,
chacun teinté de l'un des 5 registres narratifs (les mêmes que les 5 branches),
comme des pensées intrusives qui poussent le visiteur vers une posture. Ils sont
volontairement ambigus — on ne sait pas si c'est une voix extérieure ou la
sienne.

### Intention — suggérer, jamais enjoindre

Leur fonction est d'**aider le spectateur à répondre** à la question, en
amorçant des pistes émotionnelles, **pas** de lui dicter une réponse. Tout le
dispositif repose donc sur la **suggestibilité** : le très faible volume
(-30 dB, voir §3) est un choix de fond, pas un détail technique. À ce niveau,
à peine perceptibles et noyés sous la boucle, les murmures agissent comme des
pensées qui affleurent — le spectateur les fait siennes sans avoir conscience
qu'on les lui a soufflées. Montés plus fort, ils deviendraient des **injonctions**
extérieures : l'effet suggestif s'effondrerait et l'œuvre dirait au spectateur
quoi penser au lieu de l'y amener. **Le faible volume est donc constitutif du
sens, à préserver impérativement.**

---

## 1. Contenu texte (adapté v6)

Chaque murmure correspond à un registre/branche. Le sens de chaque branche est
défini dans `backend/src/classify.rs` (prompt Haiku v6, lignes 266-275, +
classifieur mots-clés). Les textes ci-dessous réorientent les murmures v5 (qui
visaient l'ancienne « offre des trois rêves » / FOMO) vers la question v6.

| Fichier | Registre | Voix (Library ElevenLabs) | Texte v5 (ancien) | **Texte v6 (validé)** | Statut |
|---|---|---|---|---|---|
| `murmur_or.mp3` | Orgueil | masculine, 40-50 ans, posée | « Que restera-t-il de toi. » | **« Imagine ce que tu pourrais devenir. »** | adapté → élévation de soi |
| `murmur_am.mp3` | Amour | féminine, 30-40 ans, tendre | « Ils n'attendent que ça de toi. » | **« Pense à ceux que tu aimes. »** | adapté → au service des proches |
| `murmur_do.mp3` | Doute | indéterminée, jeune adulte, hésitante | « Tu n'en es même pas sûr. » | **« Tu n'en es même pas sûr. »** | conservé (agnostique) |
| `murmur_pe.mp3` | Peur | masculine, 50-60 ans, sèche, chuintée | « Tu n'auras pas d'autre chance. » | **« Bientôt, on n'aura plus besoin de toi. »** | adapté → remplacement / obsolescence |
| `murmur_me.mp3` | Méfiance | féminine, 50-60 ans, calme, presque amusée | « Rien n'est jamais gratuit. » | **« Rien n'est jamais gratuit. »** | conservé (colle aux marqueurs « à quel prix », « en échange ») |

**Justification de l'alignement v6** (cf. `classify.rs`) :

- **Orgueil** = attente que l'IA permette une élévation personnelle/collective →
  un murmure qui flatte l'ambition, la projection de soi.
- **Amour** = attente que l'IA serve les proches → un murmure qui ramène aux
  êtres aimés.
- **Doute** = incertitude/neutralité → le murmure méta « tu n'en es même pas
  sûr » sape la réponse elle-même, indépendant de la question. Conservé.
- **Peur** = peur d'être remplacé, rendu obsolète, dépassé, inutile → un murmure
  d'obsolescence (et non plus de FOMO/rareté comme en v5).
- **Méfiance** = refus, « à quel prix », « en échange » → « rien n'est jamais
  gratuit » colle exactement aux marqueurs du classifieur. Conservé.

> Textes **validés** pour la v6. Les slugs et noms de fichiers
> (`murmur_or/am/do/pe/me.mp3`) sont indépendants de la formulation → un ajustement
> éditorial ultérieur ne nécessite **aucune modif de code**, seulement une
> régénération du fichier audio.

---

## 2. Génération (ElevenLabs)

- **5 voix DIFFÉRENTES** de la Library (le but est qu'on ne reconnaisse pas la
  même personne d'un murmure à l'autre — suggérer des appartenances subjectives
  distinctes : un proche, un parent, soi-même…).
- Modèle : `eleven_multilingual_v2`.
- **Stability : 40** (laisser passer la texture chuchotée).
- **Similarity Boost : 70**.
- **Style Exaggeration : 0** (surtout pas d'expressivité ajoutée).
- **Speaker Boost : OFF**.
- Diction : **chuchotement**, durée cible **1,5 à 2 s** par ligne.

> ⚠️ **Pas de tag `[whispers]` ici.** Les *audio tags* (`[whispers]`, `[sighs]`…)
> sont une fonctionnalité du modèle **v3** uniquement ; `eleven_multilingual_v2`
> ne les interprète pas (il risque même de les lire littéralement). En v2 il
> n'existe aucun bouton « whisper ». Le caractère murmuré s'obtient donc par
> **deux leviers seulement** :
> 1. le **choix d'une voix Library naturellement soufflée/intime** (seul levier
>    « voix » disponible en v2) ;
> 2. le **post-traitement** (§3).
>
> On ne cherche pas un chuchotement ASMR net, mais un **murmure de mémoire
> étouffé** : la chaîne LPF 4 kHz + reverb + faible niveau produit cet effet
> perceptif sans whisper phonétique exact. (À noter : la signature acoustique
> d'un vrai whisper vit au-dessus de ~4 kHz — le passe-bas la couperait de toute
> façon. Le rendu visé est cohérent avec la v2.)

**Critère de validation des 5 voix** : faire écouter les 5 murmures dans le
désordre, à volume très bas, sans contexte, à 2-3 personnes, et demander « est-ce
la même personne qui parle ? ». La réponse doit être « non ». Si « oui »,
regénérer la plus proche avec une autre voix de la Library.

---

## 3. Post-traitement (DaVinci / Audacity)

Appliqué sur chaque fichier **avant** export final :

1. **Filtre passe-bas ~4 kHz** (texture « souvenir » étouffée).
2. **Reverb courte « souvenir »** : decay 0,4 s, dry/wet 25 %.
3. **Normalisation à -30 dB** — niveau **délibérément très faible** : c'est ce qui
   garde les murmures dans le registre de la **suggestion** et non de l'injonction
   (cf. *Intention* en tête de doc). Ne pas remonter ce niveau, même si les voix
   paraissent « trop discrètes » à l'écoute isolée : elles sont calibrées pour la
   boucle, pas pour une écoute au casque hors contexte.
4. **Export MONO obligatoire** — le pan gauche/droite est appliqué **à
   l'exécution** par le frontend (voir §4.3), aléatoirement à chaque lecture. Le
   `StereoPannerNode` ne positionne proprement une source que si elle est mono ;
   sur une source stéréo il *mélange* les canaux au lieu de repositionner, et toute
   info stéréo déjà présente (ex. reverb stéréo) parasite le pan. Donc : **ne pas
   panner dans DaVinci**, et collapser/exporter en mono (la reverb peut rester,
   mais sommée en mono). Bonus : fichier ~2× plus léger.

> Workflow recommandé : générer/monter en **WAV mono** (lossless pour le
> post-traitement), puis **exporter en MP3 mono** pour la livraison (128 kbps CBR
> suffisent largement vu le passe-bas à 4 kHz et le niveau -30 dB ; le WAV en
> livraison n'apporterait aucun gain audible pour ~30× le poids).

---

## 4. Implémentation technique (déjà en place)

### 4.1. Emplacement des fichiers

| Emplacement | Rôle |
|---|---|
| `assets/placeholder/murmur_*.mp3` | Placeholders **muets** commités, pour le mode offline / dev sans R2 |
| `assets/audio/murmur_*.mp3` | Vrais fichiers qualité prod, **local uniquement** (`.gitignore`) avant upload |
| R2 (racine du bucket, `murmur_*.mp3`) | Diffusion production via `R2_BASE` |

Le `src` de chaque clip pointe sur `assets/placeholder/` (offline) ; le `r2_key`
est résolu en `${R2_BASE}/<r2_key>` dès que `R2_BASE` est défini.

### 4.2. Configuration — `frontend/scenario.json`

Bloc `audio.murmurs` :

```json
"murmurs": {
  "label": "murmures de mémoire",
  "gain_db": -30,
  "silence_trigger_ms": 2500,
  "interval_ms": 4000,
  "max_per_session": 3,
  "shuffle": true,
  "pan_random": true,
  "pan_spread": 0.9,
  "clips": [
    { "src": "assets/placeholder/murmur_or.mp3", "r2_key": "murmur_or.mp3" },
    { "src": "assets/placeholder/murmur_am.mp3", "r2_key": "murmur_am.mp3" },
    { "src": "assets/placeholder/murmur_do.mp3", "r2_key": "murmur_do.mp3" },
    { "src": "assets/placeholder/murmur_pe.mp3", "r2_key": "murmur_pe.mp3" },
    { "src": "assets/placeholder/murmur_me.mp3", "r2_key": "murmur_me.mp3" }
  ]
}
```

L'étape `question` active la couche via le flag `"murmurs": true`.

| Paramètre | Valeur | Sens (scénario) |
|---|---|---|
| `gain_db` | -30 | Niveau de chaque murmure (appliqué en linéaire sur `audio.volume`) |
| `silence_trigger_ms` | 2500 | Délai de silence avant le **premier** murmure (« si silence > 2-3 s ») |
| `interval_ms` | 4000 | Espacement entre deux murmures successifs |
| `max_per_session` | 3 | Plafond « 2-3 par session » |
| `shuffle` | true | Ordre tiré au sort (seed décorrélée du pool visuel) |
| `pan_random` | true | Active le pan gauche/droite aléatoire (`StereoPannerNode`) |
| `pan_spread` | 0.9 | Amplitude max du pan (`±0.9` ; `1.0` = 100 % dans une oreille) |

### 4.3. Logique — `frontend/index.html`

Fonctions : `initMurmurs()` / `startMurmurs()` / `stopMurmurs()`.

- **Lecture & spatialisation** : chaque murmure est un `HTMLAudioElement` routé
  dans Web Audio (`spatialCtx`) via
  `createMediaElementSource → GainNode(gain_db) → StereoPannerNode → destination`.
  Le passe-bas/reverb restent bakécisés dans les fichiers ; le navigateur
  n'applique que le **gain** et le **pan**. À chaque déclenchement, un pan fixe est
  tiré au sort dans `[-pan_spread, +pan_spread]` et tenu pour toute la durée du
  fragment (pas de mouvement). **Fallback** : si Web Audio / `createStereoPanner`
  indisponible, lecture centrée avec gain sur `el.volume` (pas de crash).
- **Tirage** : `seededShuffle(urls, (session.seed ^ 0x9e3779b9) >>> 0)` — ordre
  reproductible par session mais indépendant du pool visuel `pool_b`. Le pan, lui,
  est tiré en `Math.random()` à chaque lecture (non seedé : varie d'une lecture à
  l'autre).
- **Cycle de vie** :
  - `initMurmurs()` : appelé dans `startV4()` après `initSession()` (besoin de la
    seed) et `initPoolOverlays()`.
  - `startMurmurs()` : déclenché à l'entrée dans la boucle (`v4DoVideo`, sur le
    flag `step.murmurs`). Programme le 1er murmure à `silence_trigger_ms`, puis
    les suivants toutes les `interval_ms`, jusqu'à `max_per_session`.
  - `stopMurmurs()` : appelé **dès la première parole détectée** (callback
    `onSpeechStart` du VAD dans `v4DoRecording`), ainsi qu'à la sortie de boucle
    (fin d'enregistrement, micro refusé) et dans `endExperience()`.

Autrement dit : si le visiteur répond vite, aucun murmure ne se déclenche ; s'il
hésite, ils remplissent le silence jusqu'à ce qu'il parle.

### 4.4. Placeholders muets (offline)

Les 5 fichiers de `assets/placeholder/` sont des MP3 **muets valides**
(MPEG-1 Layer III, mono, 32 kbps, ~2 s — trames silencieuses). Ils garantissent
que le mode `offline` ne génère pas de 404 et tourne sans aucun vrai asset. Ils
seront remplacés par les vrais murmures (via R2) en production.
