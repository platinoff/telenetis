# Security — telenetis

telenetis is a network-facing Telegram shell for the GSV hub. This file records
the threat model, the audit of 2026-12-18, and the residual risks the operator
must own. It deliberately contains no exploit detail beyond what the public
advisories and the source already state.

## Reporting

Open a GitHub issue on the GSV repository (no secrets, no live tokens in the
report), or contact the owner through the Godfather channel. Rotate any token
that may have leaked first, then report.

## Threat model in one paragraph

The server binds `0.0.0.0:9800` by design (phones on the LAN and a public
HTTPS front door must reach it). Read-only surfaces — `/health`, `/api/status`,
`/api/tickets`, `/api/roles` (read), `/api/flows`, `/api/snapshot`, `/ws`,
`/events`, `/tracker`, tracker status — are **public by design**: anyone who
can reach the port can read ticket/flow/role state and subscribe to the live
stream. Every **mutation** (board claim/done/error/reclaim, role
assign/revoke, WebGPU probe submit, testmode toggle, VM ensure) requires a
valid Telegram Mini App `initData` HMAC-SHA256 signature with a fresh
`auth_date`, verified in constant time. The `/edge/upstream/*` reverse proxy
gates POSTs the same way, or accepts direct loopback/LAN callers with no
forwarding headers; its GETs stay open. Treat network reachability of `:9800`
as read access to operational state: keep it on a trusted LAN or behind a TLS
reverse proxy, and never expose it raw to the internet.

## Operator checklist

- **Bind host:** default `0.0.0.0` (LAN-first, phones reach the Mini App).
  Set `TELENETIS_HOST=127.0.0.1` to pin loopback when a TLS reverse proxy is
  the only intended entry. Startup now logs a loud `SECURITY:` warning
  whenever the bind is non-loopback, a webhook URL lacks its secret, or the
  auto-tunnel is enabled — grep the log for `SECURITY:` after boot.
- Set `TELENETIS_WEBHOOK_SECRET` whenever a webhook URL is configured. Without
  it, inbound `/webhook` POSTs are accepted unauthenticated (forged Telegram
  updates). Long polling avoids the issue entirely.
- `TELENETIS_TUNNEL_ENABLED=0` in production (the auto-ngrok tunnel is a dev
  convenience and is on by default when a public URL is needed).
- Bot token and webhook secret live only in the local `.env` / compose
  `env_file` (gitignored). Nothing secret is baked into the Docker image; the
  container runs as a non-root user with state in the `/app/data` volume.
- The server itself speaks plain HTTP. Telegram Mini App traffic must arrive
  over HTTPS — terminate TLS at a reverse proxy (Caddy/nginx) or tunnel.

## Audit 2026-12-18

Method: `cargo deny check advisories` (cargo-audit is not installed on the
audit host), source scans for secrets/`unsafe`/binds/`unwrap`, route-by-route
auth review.

Findings, most severe first:

1. **Public read surfaces + unauthenticated streams** (by design, documented
   above). `/ws`, `/events` and `/tracker` have no auth; the snapshot exposes
   tickets, flows, roles and download journal metadata to any reachable
   client. Mitigation is network placement, not code, unless the owner wants
   an auth band.
2. **Webhook secret is optional.** Configured ⇒ enforced (403 on mismatch);
   unset ⇒ forged updates accepted. Documented in the checklist; making it
   mandatory when a webhook URL is set is a candidate hardening band (it
   changes boot behaviour, so it is owner-gated).
3. **Dev tunnel defaults on.** `TELENETIS_TUNNEL_ENABLED` unset ⇒ auto-ngrok
   may publish the port. Compose and the image default it off; bare
   `cargo run` does not.
4. **Unmaintained dependencies — chrono migrated out (2026-12-18).** The two
   "unmaintained" advisories `chrono` (RUSTSEC-2026-0543) and `chrono-tz`
   (RUSTSEC-2026-0555) are gone: direct deps replaced with `jiff 1` (serde),
   chrono no longer appears in the lockfile at all. Wire format stays
   RFC3339 (`Z` instead of `+00:00`, parseable by both). No yanked crates
   in the lockfile.
5. **CSP allows two external origins** (`cdn.jsdelivr.net` for the tensor
   worker runtime, `huggingface.co` for model downloads, plus
   `telegram.org`). Everything else is `'self'`; `style-src` keeps
   `'unsafe-inline'`. Self-hosted vendor/model serving already exists
   (`/vendor/*`, `/models/*`, traversal-rejecting) — tightening CSP once the
   CDN path is retired is a known follow-up.

Clean results:

- **Secrets:** no real credentials in tracked files (only test placeholders);
  no tracked `.env`/`*.pem`/`*.key`; `.gitignore` covers them plus `data/*`.
- **`unsafe`:** zero `unsafe` blocks/functions/impls in production code.
- **`unwrap`/`expect`:** 6 + 7 in production paths (mostly static header
  values and listener bind), the rest are in tests. No `panic!`/`todo!` in
  production paths.
- **Request hardening:** 64 KiB body cap on the whole router, `nosniff`,
  `no-store`, CSP on every response, no permissive CORS layer.
- **Path traversal:** vendor/model file serving rejects `..`, absolute and
  backslash escapes and re-checks the canonical path under its root.

## Update 2026-12-28 (T8, cargo-deny 0.22.3)

`deny.toml` now pins `advisories.unmaintained = "all"` and
`unsound = "all"` explicitly, because cargo-deny 0.22.0 narrowed the
`unmaintained` default from `all` to `workspace` and added `unsound`
defaulting to `workspace` — an empty `[advisories]` would silently stop
reporting transitive findings. Measured per graph with cargo-deny 0.22.3
before and after the pin: `cargo deny --target <triple> check advisories`
is `advisories ok` (0 unmaintained, 0 unsound, 0 vulnerabilities,
0 yanked) on both `x86_64-pc-windows-gnu` and `x86_64-unknown-linux-gnu`,
before and after; the pin opened no new findings and no ignores were
added. `check licenses bans` is `bans ok, licenses ok` on both graphs
before and after (warnings only: 15 on windows-gnu — 14 duplicate-version
plus 1 `license-not-encountered` ISC — and 14 duplicate-version on
linux-gnu). The gate deny step remains licenses/bans only; advisories
stay visible for the rustsec/OSV radar, and the gate prints the installed
cargo-deny version against the 0.22.3 pin (warns, does not fail, on
mismatch; a missing cargo-deny is still a loud SKIP). The license choice
for telenetis itself remains an open owner decision — unchanged by T8.

## Known unverified item

The Docker image (rustls off Windows, `/app/data` volume paths) is verified by
reading and by the Rust gate, but a real `docker build` + boot on a Docker
host is still outstanding. Until then, treat the container path as
reviewed-but-unproven; the bare-metal/systemd and Windows supervisor paths are
the proven ones.

**T3 update — 2026-12-29:** `.config/nextest.toml` pins
`nextest-version = "0.9.150"`, the security floor for cargo-nextest
(RUSTSEC-2026-0412 / GHSA-vc25-qg58-w57c: 0.9.125..=0.9.149 allow
arbitrary code execution via a malicious portable recording under the
experimental record feature; fixed in 0.9.150). Older nextest refuses
to run in this repo (exit 92). The floor only moves up. sccache, if
used, must be 0.23.0+ (GHSA-cq5h-xgh7-v798 / GHSA-gr75-9mh4-3p26,
sccache-dist path traversal, fixed in 0.23.0; dist not enabled before
upgrade); sccache is not installed or configured by this repo.
