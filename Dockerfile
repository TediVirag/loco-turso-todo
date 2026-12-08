# syntax=docker/dockerfile:1

# ---------- build ----------
FROM rust:1-trixie AS builder
WORKDIR /app
COPY . .
# Cache mounts keep downloaded crates and compiled dependencies between builds,
# so only your own code is recompiled after a change.
RUN --mount=type=cache,target=/usr/local/cargo/registry \
    --mount=type=cache,target=/app/target \
    cargo build --release --bin myapp-cli \
 && cp target/release/myapp-cli /usr/local/bin/myapp-cli

# ---------- runtime ----------
FROM debian:trixie-slim
RUN apt-get update \
 && apt-get install -y --no-install-recommends ca-certificates \
 && rm -rf /var/lib/apt/lists/* \
 && useradd --system --create-home --uid 10001 app

WORKDIR /app
COPY --from=builder /usr/local/bin/myapp-cli /usr/local/bin/myapp-cli
# Loco reads its config and templates from disk at runtime.
COPY config ./config
COPY assets ./assets
# Local SQLite (users/auth) lives here; mount a volume to keep it.
RUN mkdir -p /app/data && chown -R app:app /app/data

USER app
ENV LOCO_ENV=production \
    DATABASE_URL=sqlite:///app/data/myapp.sqlite?mode=rwc \
    BINDING=0.0.0.0 \
    PORT=5150
EXPOSE 5150
CMD ["myapp-cli", "start"]
