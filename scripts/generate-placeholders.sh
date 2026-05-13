#!/usr/bin/env bash
# Generates minimal placeholder MP4/MP3 assets using Docker + ffmpeg.
# No local ffmpeg install required — Docker must be running.
set -euo pipefail

OUT="$(cd "$(dirname "$0")/.." && pwd)/assets/placeholder"
mkdir -p "$OUT"

FFMPEG="docker run --rm -v ${OUT}:/out jrottenberg/ffmpeg:4.4-alpine"

echo "→ intro.mp4 (3s black)"
$FFMPEG -y \
  -f lavfi -i color=c=black:s=854x480:r=24 \
  -f lavfi -i anullsrc=r=44100:cl=stereo \
  -t 3 -c:v libx264 -pix_fmt yuv420p -c:a aac -shortest -movflags +faststart \
  /out/intro.mp4

echo "→ loop.mp4 (5s dark grey)"
$FFMPEG -y \
  -f lavfi -i color=c=0x111111:s=854x480:r=24 \
  -f lavfi -i anullsrc=r=44100:cl=stereo \
  -t 5 -c:v libx264 -pix_fmt yuv420p -c:a aac -shortest -movflags +faststart \
  /out/loop.mp4

# Each branch has a distinct color for easy visual identification during tests
declare -A COLORS=(
  [orgueil]="0xFFD700"   # gold
  [amour]="0xFF4466"     # rose
  [doute]="0x888888"     # grey
  [peur]="0x4444FF"      # blue
  [mefiance]="0xFF6600"  # orange
)

for branch in orgueil amour doute peur mefiance; do
  echo "→ ${branch}.mp4 (2s ${COLORS[$branch]})"
  $FFMPEG -y \
    -f lavfi -i "color=c=${COLORS[$branch]}:s=854x480:r=24" \
    -f lavfi -i "sine=frequency=440:duration=2" \
    -t 2 -c:v libx264 -pix_fmt yuv420p -c:a aac -shortest -movflags +faststart \
    /out/${branch}.mp4
done

echo "→ beat_f.mp3 (1s tone 880 Hz)"
$FFMPEG -y \
  -f lavfi -i "sine=frequency=880:duration=1" \
  -c:a libmp3lame \
  /out/beat_f.mp3

echo ""
echo "Done. Generated files:"
ls -lh "$OUT"/*.mp4 "$OUT"/*.mp3
