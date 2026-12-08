#!/usr/bin/env bash
# One-time setup on the Ubuntu VM. Run from this folder:  sudo ./install.sh
# Needs a .env file next to this script (or already in /opt/loco-turso-todo).
set -euo pipefail
[[ $EUID -eq 0 ]] || { echo "Run with sudo"; exit 1; }

DIR=/opt/loco-turso-todo
SRC=$(dirname "$(readlink -f "$0")")

if ! command -v docker >/dev/null || ! docker compose version >/dev/null 2>&1; then
  apt-get update
  apt-get install -y docker.io docker-compose-v2
  systemctl enable --now docker
fi

install -d -m 755 "$DIR"
install -m 644 "$SRC/compose.yaml" "$DIR/compose.yaml"
install -m 755 "$SRC/update.sh" "$DIR/update.sh"
if [[ -f "$SRC/.env" ]]; then install -m 600 "$SRC/.env" "$DIR/.env"; fi
[[ -f "$DIR/.env" ]] || { echo "Missing $DIR/.env (TURSO_DATABASE_URL, TURSO_AUTH_TOKEN, JWT_SECRET)"; exit 1; }

install -m 644 "$SRC/loco-turso-todo-update.service" /etc/systemd/system/
install -m 644 "$SRC/loco-turso-todo-update.timer" /etc/systemd/system/
systemctl daemon-reload
systemctl enable --now loco-turso-todo-update.timer
systemctl start loco-turso-todo-update.service \
  || echo "First update failed (no image published yet?). The timer retries every 2 minutes."

echo "Installed. App: http://$(hostname -I | awk '{print $1}'):5150/todos"
echo "Logs: journalctl -u loco-turso-todo-update -f   |   docker compose -f $DIR/compose.yaml logs -f"
