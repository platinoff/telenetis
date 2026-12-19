<p align="center">
  <img src="docs/assets/hero.svg" alt="telenetis — Telegram Mini App + Bot for GSV Godfather, Rust Axum server on port 9800 between the GSV hub on 9999 and Telegram." width="100%">
</p>

<h1 align="center">telenetis — Telegram Mini App + Bot for GSV Godfather</h1>

<p align="center">
  A standalone <b>Rust</b> server (Axum 0.8, Tokio) on <b>port 9800</b> that bridges the
  <a href="https://github.com/platinoff/GSV">GSV</a> Godfather channel to Telegram:
  bot commands, a Mini App board/flows/roles UI, and live WS/SSE streams.
  It is a <i>commutation plugin</i> of the GSV ecosystem — GSV stays the hub and
  state owner, telenetis never grows into a second orchestrator.
</p>

---

## What it does

| Surface | What |
|---|---|
| **Bot** | `/start /status /board /flows /roles /probe /help`, webhook (`POST /webhook`) or long polling, Mini App `web_app` button |
| **Mini App UI** | Dashboard, ticket board (claim/done/error/reclaim), flows, roles, workers/devices, WebGPU probe, browser tensor worker page |
| **Live streams** | `GET /ws` (WebSocket) + `GET /events` (SSE) broadcast of `FlowEvent`s; WS torrent tracker relay at `/tracker` |
| **GSV bridge** | Polls the GSV hub bus v1 every 5 s, syncs tickets/presence, forwards board actions to GSV `/api/tickets/*` |
| **Roles** | `Host\|Mate\|Guest\|Observer` directory persisted as JSONL, assign/revoke via initData-checked API |

## Quickstart

<p align="center">
  <img src="docs/assets/quickstart.svg" alt="telenetis quickstart: configure .env, cargo run or docker compose up, verify GET /health on 127.0.0.1:9800." width="100%">
</p>

Config is env-driven (`src/config.rs`). Create a local `.env` (gitignored, never commit a real token):

```bash
TELENETIS_BOT_TOKEN=<from BotFather>
TELENETIS_GSV_URL=http://127.0.0.1:9999
TELENETIS_PORT=9800
# TELENETIS_HOST=127.0.0.1   # optional: pin loopback (default 0.0.0.0 LAN-first; read API is public — see SECURITY.md)
TELENETIS_WEBHOOK_SECRET=<random string, recommended with a webhook>
TELENETIS_TUNNEL_ENABLED=0
```

Run it directly:

```bash
cargo run
curl http://127.0.0.1:9800/health
```

Or with Docker (state persists in the `telenetis_data` volume mounted at `/app/data`;
roles and logs are pinned into that volume by the image):

```bash
docker compose up -d --build
docker compose ps
curl http://127.0.0.1:9800/health
```

Notes:

- Without `TELENETIS_WEBHOOK_URL` the bot uses long polling — no public tunnel needed.
  Telegram Mini App buttons need a public HTTPS base (`TELENETIS_PUBLIC_URL` behind a
  TLS reverse proxy, or the dev tunnel); the server itself is plain HTTP on 9800.
- TLS for outbound HTTPS (Telegram/GSV clients) is per-target: **rustls** off Windows
  (Linux/Docker, no OpenSSL C stack), **native-tls** (schannel) on Windows.
- Production deploy (Docker, systemd, Windows always-on supervisor, env matrix,
  post-boot verification): [`docs/ops.md`](docs/ops.md).

## Architecture

<p align="center">
  <img src="docs/assets/architecture.svg" alt="telenetis architecture: GSV hub bus poll and tickets into telenetis on 9800, Telegram webhook or polling, Mini App snapshot and board actions over WS/SSE, initData HMAC and a 64 KiB body cap." width="100%">
</p>

```
GSV (9999)  <--HTTP-->  Telenetis (9800)  <--HTTPS-->  Telegram Bot API
              bus v1 poll (5s)                webhook POST /webhook
              tickets sync                     inline keyboard web_app
              WS/SSE broadcast  <--WS-->  Mini App UI (board/flows/roles)
```

- `src/config.rs` — env config; `src/state.rs` — `AppState` (bus queue, presence,
  tickets, flows capped at 1000, broadcast channel, roles).
- `src/gsv/` — hub client, bus v1 envelope, 5 s poll loop, ticket sync.
- `src/bot/` — Telegram API client, commands, webhook/polling, Mini App button.
- `src/security/` — Telegram `initData` HMAC-SHA256 verification (freshness +
  constant-time compare), 64 KiB request body cap, security headers/CSP.
- `src/stream/` — WS + SSE; `src/tracker.rs` — WebTorrent signaling relay;
  `src/edge.rs` — poolAI edge read-model and the gated `/edge/upstream/*` proxy.
- `src/ui/` — Mini App pages/API (thin HTML/CSS/JS glue; all logic in Rust).
- `src/bin/telenetis_live.rs` — Windows keep-live supervisor (debug→live copy + respawn).

Full module/API map: [`docs/README.md`](docs/README.md). Concept:
[`docs/CONCEPT.md`](docs/CONCEPT.md). Handoff: [`docs/HANDOFF_NEW_SESSION.md`](docs/HANDOFF_NEW_SESSION.md).

## Status

- Crate `0.2.0`, edition 2021. Gate: `cargo fmt -- --check` → `cargo clippy --all-targets`
  → `cargo test` (**330** tests green on the Linux port branch).
- Linux/Docker port: rustls off Windows, Docker runtime paths pinned into the
  `/app/data` volume. The Docker image build still needs confirmation with a real
  `docker build` on a Docker host (see [`SECURITY.md`](SECURITY.md) notes and ops doc).
- Windows is the canonical always-on home (MSYS2 + `stable-x86_64-pc-windows-gnu`,
  supervisor keeps `:9800` alive next to GSV `:9999`).

## Security

See [`SECURITY.md`](SECURITY.md): threat model, what is public vs initData-checked,
dependency audit results, and how to report a problem. Short version: mutations are
Telegram-`initData`-checked, the webhook secret is strongly recommended, and read-only
status/snapshot surfaces are public by design — put a TLS reverse proxy in front and
do not expose `:9800` raw to the internet.

## Relation to GSV

Part of the [GSV ecosystem](https://github.com/platinoff/GSV): GSV is the hub
(vision server + workflow, `:9999`), PoolAI is the neighbouring coordinator, and
telenetis is the Telegram shell plugin. Grid/edge calls go through the GSV hub
(`/api/edge`), never directly off-box. Rust-first canon: runtime/API/tests in `.rs`,
UI is thin glue, one band = one commit, gate before merge.
