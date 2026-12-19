# syntax=docker/dockerfile:1
#
# telenetis — Telegram Mini App + Bot for GSV Godfather (port 9800)
#
# Multi-stage build: Rust builder -> slim runtime. Bind 0.0.0.0:9800.
# Runtime config/secrets come from env (TELENETIS_*); none baked in.
# Runs the plain server binary (main.rs, graceful shutdown on SIGTERM) so a
# container/manifest (docker restart=dependent, systemd) handles rescheduling.

FROM rust:1-bookworm AS builder
WORKDIR /build
# cmake: aws-lc-sys (reqwest rustls off Windows) builds its C core with it.
# pkg-config/libssl-dev are now unused (no openssl-sys on Linux) but kept
# until a Docker build proves the slimmer builder; same for the runtime
# openssl package below.
RUN apt-get update && apt-get install -y --no-install-recommends \
    cmake pkg-config libssl-dev ca-certificates && rm -rf /var/lib/apt/lists/*
COPY Cargo.toml Cargo.lock ./
COPY src ./src
COPY tests ./tests
RUN cargo build --locked --release --bin telenetis

FROM debian:bookworm-slim AS runtime
RUN apt-get update && apt-get install -y --no-install-recommends \
    ca-certificates openssl wget && rm -rf /var/lib/apt/lists/* \
    && useradd --create-home --uid 10001 --shell /usr/sbin/nologin telenetis
WORKDIR /app
COPY --from=builder /build/target/release/telenetis /app/telenetis
RUN mkdir -p /app/data/logs \
    && chown -R telenetis:telenetis /app
USER telenetis
EXPOSE 9800
ENV TELENETIS_PORT=9800
ENV TELENETIS_TUNNEL_ENABLED=0
# Compiled-in defaults resolve from CARGO_MANIFEST_DIR=/build (builder
# WORKDIR), which does not exist in the runtime image: roles/testmode
# would silently fail to persist (/build/data/...) and logs would fall
# back to temp (/build/target/live/logs). Pin every writable path into
# the /app/data volume (testmode.jsonl rides along as a sibling of
# the roles file, state.rs). (.env is read from /build/.env and silently
# skipped — config comes from real env / compose env_file instead.)
ENV TELENETIS_ROLES_FILE=/app/data/roles.jsonl
ENV TELENETIS_LOG_DIR=/app/data/logs
HEALTHCHECK --interval=30s --timeout=5s --start-period=10s --retries=3 \
  CMD ["/bin/sh", "-c", "wget -qO- http://127.0.0.1:9800/health >/dev/null 2>&1 || exit 1"]
CMD ["/app/telenetis"]
