#!/usr/bin/env bash
# Lance toute la plateforme en local avec les bouchons (stub-apis) à la place de
# Whisper et Claude : boucle complète, zéro token API, latence simulée.
#
# Usage :
#   scripts/dev-stub.sh                 # build + up en avant-plan (Ctrl-C pour arrêter)
#   scripts/dev-stub.sh -d              # build + up détaché, attend la disponibilité
#   scripts/dev-stub.sh -d --branch peur   # idem + force la branche de la prochaine session
#   scripts/dev-stub.sh --down          # arrête et supprime la stack
#
# Variables d'env honorées (avec valeurs par défaut) :
#   MODE=public  WHISPER_DELAY_MS=800-2500  CLAUDE_DELAY_MS=400-1200  R2_BASE=
set -euo pipefail

ROOT="$(cd "$(dirname "$0")/.." && pwd)"
cd "$ROOT"

COMPOSE=(docker compose -f docker-compose.local.yml -f docker-compose.stub.yml)
FRONTEND_URL="http://localhost:8080"
STUB_URL="http://localhost:8090"

DETACH=0
BRANCH=""

while [[ $# -gt 0 ]]; do
  case "$1" in
    -d|--detach) DETACH=1 ;;
    --branch) BRANCH="${2:-}"; DETACH=1; shift ;;
    --down) "${COMPOSE[@]}" down; echo "Stack arrêtée."; exit 0 ;;
    -h|--help) sed -n '2,12p' "$0" | sed 's/^# \{0,1\}//'; exit 0 ;;
    *) echo "Option inconnue : $1" >&2; exit 1 ;;
  esac
  shift
done

# Prérequis : Docker
if ! command -v docker >/dev/null 2>&1; then
  echo "Erreur : Docker est requis mais introuvable." >&2
  exit 1
fi

# Assets placeholder : sans eux, les vidéos des branches ne se chargent pas en local.
if ! ls assets/placeholder/*.mp4 >/dev/null 2>&1; then
  echo "→ Aucun placeholder trouvé, génération via scripts/generate-placeholders.sh"
  bash scripts/generate-placeholders.sh
fi

# Par défaut, on cible la vraie boucle (Whisper + Claude bouchonnés).
export MODE="${MODE:-public}"
export R2_BASE="${R2_BASE:-}"
export WHISPER_DELAY_MS="${WHISPER_DELAY_MS:-800-2500}"
export CLAUDE_DELAY_MS="${CLAUDE_DELAY_MS:-400-1200}"

if [[ "$DETACH" -eq 0 ]]; then
  echo "→ Démarrage en avant-plan (Ctrl-C pour arrêter)"
  echo "   Frontend : $FRONTEND_URL    Bouchon : $STUB_URL"
  exec "${COMPOSE[@]}" up --build
fi

echo "→ Démarrage détaché (build)…"
"${COMPOSE[@]}" up --build -d

# Attente de la disponibilité du bouchon (et donc du réseau de la stack).
echo -n "→ Attente du bouchon sur $STUB_URL "
for _ in $(seq 1 30); do
  if curl -sf "$STUB_URL/__control/state" >/dev/null 2>&1; then
    echo "OK"; break
  fi
  echo -n "."
  sleep 1
done

if ! curl -sf "$STUB_URL/__control/state" >/dev/null 2>&1; then
  echo
  echo "Erreur : le bouchon ne répond pas. Logs :" >&2
  "${COMPOSE[@]}" logs --tail 30 stub-apis >&2
  exit 1
fi

if [[ -n "$BRANCH" ]]; then
  echo "→ Branche forcée pour la prochaine session : $BRANCH"
  curl -sf -X POST "$STUB_URL/__control/next" \
    -H 'content-type: application/json' \
    -d "{\"branch\":\"$BRANCH\"}" >/dev/null
fi

cat <<EOF

Plateforme lancée (mode=$MODE, bouchons actifs) :
  • Frontend         $FRONTEND_URL
  • Bouchon API      $STUB_URL
  • Forcer une fin   curl -X POST $STUB_URL/__control/next -H 'content-type: application/json' -d '{"branch":"mefiance"}'
  • État des files   curl $STUB_URL/__control/state
  • Logs             ${COMPOSE[*]} logs -f
  • Arrêt            scripts/dev-stub.sh --down
EOF
