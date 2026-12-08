#!/usr/bin/env bash
# Pulls the latest image and restarts the app only if the image changed.
# Run every 2 minutes by loco-turso-todo-update.timer.
set -euo pipefail
cd "$(dirname "$(readlink -f "$0")")"

before=$(docker compose images -q app 2>/dev/null || true)
docker compose pull --quiet
docker compose up -d --remove-orphans --quiet-pull
after=$(docker compose images -q app 2>/dev/null || true)

if [[ "$before" != "$after" ]]; then
  echo "Deployed new image: ${after}"
  docker image prune -f >/dev/null
fi
