# Automatic deployment to an Ubuntu VM

1. A push to `main` runs `.github/workflows/ci.yaml`: tests, then builds the Docker
   image and publishes it as `ghcr.io/tedivirag/loco-turso-todo:latest`.
2. On the VM, `loco-turso-todo-update.timer` runs `update.sh` every 2 minutes. It pulls
   the image and restarts the app only when the image changed.

## One-time VM setup

Copy this folder plus a `.env` (TURSO_DATABASE_URL, TURSO_AUTH_TOKEN, JWT_SECRET) to the VM, then:

    sudo ./install.sh

## Useful commands on the VM

    systemctl list-timers loco-turso-todo-update.timer      # next check
    journalctl -u loco-turso-todo-update -f                  # update log
    docker compose -f /opt/loco-turso-todo/compose.yaml logs -f   # app log
    sudo systemctl start loco-turso-todo-update              # update right now
