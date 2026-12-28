# Telenetis — HANDOFF (new session)

## Банда T8 2026-12-28 — cargo-deny 0.22.3 scope pin (Muse Linux)
- **База:** `main` `a804224` (remote звірено ls-remote + list_commits перед бандою; гілки `band/t8-cargo-deny` у remote не було). Одна банда — один коміт, доставка snapshot-push: `band/t8-cargo-deny` → той самий snapshot у `main`.
- **Суть:** cargo-deny 0.22.0 звузив дефолт `advisories.unmaintained` з `all` до `workspace` і додав `unsound` з дефолтом `workspace`. У `deny.toml` тепер явно `unmaintained = "all"` + `unsound = "all"` з обґрунтуванням і піном інструмента 0.22.3 (`cargo install cargo-deny --version 0.22.3 --locked`), як у GSV/ORR_DESKTOP/LinFS/rebook/gsv-fruttyfly. Політику не послаблювали, ignore не додавали; ліцензія telenetis — досі відкрите рішення власника, без змін.
- **Виміряно до/після (cargo-deny 0.22.3, обидва графи):** до — windows-gnu і linux-gnu `advisories ok` (0 знахідок); після піна — так само `advisories ok` на обох: 0 unmaintained, 0 unsound, 0 vulnerability, 0 yanked. Пін нових знахідок не відкрив. `check licenses bans` — `bans ok, licenses ok` на обох графах до і після (warnings: 15 windows-gnu — 14 duplicate-version + 1 `license-not-encountered` ISC; 14 duplicate-version linux-gnu).
- **Механіка gate без змін:** deny-крок `cargo xtask gate` — licenses+bans hard по обох графах, advisories видимі, блокування за rustsec/OSV радаром (SECURITY.md оновлено цифрами). Gate тепер друкує версію cargo-deny проти піна 0.22.3 і попереджає при розбіжності (не фейлить; відсутній cargo-deny — як і раніше гучний SKIP). Контрактний тест `deny_toml_pins_advisory_scope_all` у `telenetis_xtask` пінить обидва рядки політики і пін версії.
- **Gate Linux** (`RUSTUP_TOOLCHAIN=stable-x86_64-unknown-linux-gnu`, windows-gnu пін у rust-toolchain.toml не чіпали): `cargo xtask gate` PASS 94.4s / 5.9s теплий — fmt PASS 0.4s, clippy PASS 52.1s (`--all-targets`), тести 337 passed / 0 failed / 0 ignored, deny PASS обидва графи (cargo-deny 0.22.3 pinned; 2.5s + 0.8s). Перший холодний прогін впав на `Disk quota exceeded` у clippy (не тести; звільнено target/ уже доставлених T8-checkout-ів), повторний — PASS. Ratio: канонічного loc-audit у дереві нема, не вигадували.
- **Windows/MSYS2 приймання (не перевірялось на Linux):** у MSYS2 bash `unset RUSTUP_TOOLCHAIN`, `cd /s/rust/telenetis`, `git fetch origin && git checkout main && git status -sb`, потім `cargo xtask gate`. Очікувано: той самий PASS; якщо cargo-deny на боксі іншої версії — gate попередить про пін 0.22.3, але не впаде; якщо cargo-deny нема — SKIP, як раніше.
- **Що лишилось:** T8 по екосистемі після цієї банди — 4 доступні (poolAI, llama-rs, rusty-engine, adoreble_wifi), owner-gate/read-only 6 не чіпали, RS27-5 не перевідкривали. У telenetis відкриті рішення власника без змін: ліцензія, LAN-піни `TELENETIS_HOST=127.0.0.1` + `TELENETIS_TUNNEL_ENABLED=0` у проді, docker build підтвердження.

## 2026-12-22 (SubQ Windows): `topcoat-ui` flipped to default
- `topcoat-ui` тепер у `default`; `/board` віддає Topcoat-сторінку, решта маршрутів (API, статика, WS) проходять через `TowerRoute` до axum; міст `RemoteAddr` → `ConnectInfo` лишається.
- `/board`: збережено axum-контракт — `Cache-Control: no-store` (Topcoat layer) і `<body class="platform-unknown">` (клас береться з `board.html`).
- Parity-тести в `ui::tests::topcoat_parity`: head/body/body-class `/board` = axum-сторінка, no-store на обох; `/health` через Topcoat = axum.
- `cargo xtask gate` PASS 52.8s (fmt/clippy/test/deny).

## Приймання `linux-port` 2026-12-20 (SubQ Windows, MSYS2): MERGED
- `linux-port` (snapshot `a7ece47`: Muse 2026-12-18..20 — deny.toml, `.cursor/rules`, README/SECURITY/SVG, jiff, OpenCode V2) → `main` merge `6d4c843` (`--no-ff`). `linux-port` видалено локально й на remote, дерево чисте.
- Windows-гейт `cargo xtask gate`: **PASS 121.5s** — fmt PASS 3.5s · clippy PASS 53.3s · test PASS **333 passed / 0 failed** (317 lib + 16 інтеграційних) · deny PASS обидва графи 9.9s+9.9s (windows-gnu + linux-gnu: `bans ok, licenses ok`; duplicate-warnings — warn за каноном).
- Ліцензія telenetis, LAN-піни, RS27-5 — без змін, рішення власника.

## Банда автоматизації 2026-12-20 (Muse Linux): OpenCode конфіг V1→V2
- `opencode.json` переведено у native V2 форму як GSV/LinFS: `skills` масивом (був об'єкт `skills.paths`), MCP під `mcp.servers` (був напряму `mcp.<name>`). Значення і Windows-шляхи `S:/rust/GSV/...` дослівно, код не чіпався.
- Лишилось V1-конфігів в екосистемі після цієї банди: 7 sibling (poolAI, rebook, llama-rs, ORR_DESKTOP, adoreble_wifi, gsv-fruttyfly, rusty-engine), по одній банді на проєкт.
- Гейт: див. коміт банди; SubQ Windows MSYS2 `cargo xtask gate`.



## Банда автоматизації 2026-12-19 (Muse Linux): власні Cursor rules
- Додано мінімальний набір `.cursor/rules/` саме telenetis (3 файли, форма — як у rusty-engine, зміст не копійований): `telenetis.mdc` (alwaysApply: commutation plugin :9800, не оркестратор, grid тільки через GSV `/api/edge`, TLS per-target schannel Windows / rustls поза Windows, бан openssl/openssl-sys, Docker дані тільки `/app/data`, ліцензія — owner decision pending, не вигадувати, LAN-first + гучні `SECURITY:` warnings); `msys2-windows-gnu.mdc` (alwaysApply: MSYS2 bash, не PowerShell, пін `stable-x86_64-pc-windows-gnu` пливе з stable — без хардкоду версії, `RUSTUP_TOOLCHAIN` на Windows не експортувати, пастка порожнього user-name у PATH, npm/Node нема, Linux override `RUSTUP_TOOLCHAIN=stable-x86_64-unknown-linux-gnu`); `rust-band-gate.mdc` (globs src/tests/Cargo/deny/rules: Rust-first edition 2021, одна банда ≤10 задач / один коміт, гейт `cargo xtask gate` з deny per-graph, handoff у тому ж коміті, стейджинг поіменно, ніколи `git add -A`).
- Гейт однією командою `cargo xtask gate` (Linux override): **PASS 8.1с** — fmt PASS, clippy PASS, тести **333/0** (317 lib + 16 інтеграційних), **deny PASS обидва графи** (`bans ok, licenses ok`; duplicate-warnings — warn за каноном). Код не чіпався, тільки `.mdc` + цей handoff.
- Стан гілок на старті банди: remote `main` `1f4f7db`, remote `linux-port` `6e81c4b` (deny snapshot), локально `linux-port` чиста; SubQ ще не мерджив.
- Відкриті рішення власника (без змін): ліцензія telenetis; LAN-піни `TELENETIS_HOST=127.0.0.1` + `TELENETIS_TUNNEL_ENABLED=0` у проді; RS27-5.

## Банда захисту 2026-12-19 (Muse Linux): deny.toml + cargo-deny у гейті
- Додано `deny.toml` за зразком GSV: `[graph]` обидва shipping-графи (`x86_64-pc-windows-gnu` native-tls/schannel, `x86_64-unknown-linux-gnu` rustls+aws-lc, all-features off); `[licenses]` allow тільки реально присутні (MIT, Apache-2.0, BSD-3-Clause, ISC, BSL-1.0, Unlicense, Unicode-3.0; BSD-2/CC0/MIT-0 — лише OR-альтернативи до MIT/Apache, окремо не дозволені); `[bans]` `multiple-versions = "warn"` + бан `openssl`/`openssl-sys` на обох графах (tripwire: openssl уже виведений per-target TLS-сплітом; `openssl-probe` у linux-графі — не openssl, не забанений); `[advisories]` видимі, блокінг лишається за rustsec/OSV радаром (канон GSV).
- **Ліцензія — рішення власника, досі відкрите:** LICENSE не вигадували й не додавали. Власний крейт без `license` оброблено чесно: `publish = false` у Cargo.toml (app, на crates.io не публікується) + `[licenses.private] ignore = true` у deny.toml з коментарем — ignore покриває тільки unpublished workspace-крейт, усі залежності перевіряються. Власник обере ліцензію → додати LICENSE + `license`, прибрати `publish = false` і private-ignore одним коммітом.
- Гейт однією командою `cargo xtask gate` (Linux, `RUSTUP_TOOLCHAIN=stable-x86_64-unknown-linux-gnu`): **PASS 24.9с** — fmt PASS, clippy PASS, тести **333/0** (317 lib + 16 інтеграційних), **deny PASS обидва графи** (`licenses ok, bans ok`, більше не SKIP). Warnings deny: 7 duplicate-пар на граф (base64, block-buffer, cpufeatures, crypto-common, digest, syn, tower-http — warn за каноном) + 1 `license-not-encountered` ISC на windows-графі (ISC тільки linux rustls-стек). Окремо вручну: `check advisories` — `advisories ok` обидва графи.
- SubQ на Windows: для deny-кроку потрібен встановлений cargo-deny (`cargo install cargo-deny`), інакше гейт чесно напише SKIP замість PASS. Windows-код цією бандою не чіпався; `rust-toolchain.toml` дослівний.
- Стан гілок на старті банди: remote `main` `1f4f7db` (не пішов вперед, мердж не потрібен), remote `linux-port` `2a68c96`, SubQ ще не мерджив.

## Dep-health банда 2026-12-18 (Muse Linux): chrono → jiff
- `chrono 0.4` + `chrono-tz 0.10` замінено на `jiff 1` (serde); chrono повністю зник із Cargo.lock (RUSTSEC-2026-0543/0555 закрито). `DateTime<Utc>` → `jiff::Timestamp`, `roles/tz.rs` → `jiff::tz::TimeZone`. Wire: RFC3339, `Z` замість `+00:00` (парситься обома).
- Гейт Linux: fmt чисто, clippy `-D warnings` 0, тести 333/0 (317 lib + 16 інтеграційних).
- Власнику: ліцензія telenetis ніде не заявлена (немає LICENSE і в Cargo.toml) — яка? Решта екосистеми MIT. deny.toml можна додавати наступною бандою за зразком GSV.

## LAN-банда 2026-12-18 (Muse Linux, ця гілка)
- `TELENETIS_HOST` (дефолт `0.0.0.0` LAN-first без змін; `127.0.0.1` = loopback за проксі) + гучні `SECURITY:` warning-и при старті: non-loopback bind / webhook без секрету / увімкнений авто-тунель. Read-поверхні лишаються публічними за дизайном, мутації — initData.
- Гейт Linux: fmt чисто, clippy `-D warnings` 0, тести 333/0. Ratio: канонічного loc-audit у дереві нема; банда додала тільки Rust+docs, ratio не погіршено.
- Власнику: вирішити, чи пінити `TELENETIS_HOST=127.0.0.1` + `TELENETIS_TUNNEL_ENABLED=0` у проді; auth на read-API — окрема owner-банда, якщо захоче.

## 🔴 ПРИЙМАННЯ 2026-12-18 — Muse (Linux) → SubQ (Windows S:/rust)

Власник скаже: **«продовжуй згідно планів»** — це і є інструкція прийняти цю гілку.
Автор роботи нижче: **Muse у Linux** (2026-12-18), Windows-збірка НЕ перевірялась — її перевіряє **SubQ під Windows**.

- **Гілка:** `linux-port` поверх `main`; пуш у GitHub заблокований, доки власник не вибере репозиторії для GitHub App (403 Resource not accessible by integration). Коли гілка з'явиться на remote — `git fetch origin && git checkout linux-port`.
- **Коміти Muse (від бази до HEAD, без цього handoff-коміту):**
  - `82ed0a0` прибрано unused uuid
  - `cbe741c` TLS per-target: native-tls Windows / rustls поза Windows
  - `b104bce` Docker: roles/log у /app/data volume, .dockerignore, --locked
  - `3869810` README + SVG + SECURITY
- **Що зроблено:** openssl поза Linux-графом; Docker дані більше не пишуться в /build і не губляться; clippy чистий.
- **Гейт на Linux (Muse):** 330/0 тестів, clippy 0, ratio 97.5% за каноном.
- **Ризики саме Windows-збірки:** Docker-збірка справжнім docker НЕ підтверджена (на VM нема docker; cmake у builder додано під aws-lc-sys, libssl лишилась мертвою вагою); Windows native-tls гілка дослівна, перевірити збірку.
- **Наступні банди за планом:** підтвердити docker build + volume ownership; LAN read-API 0.0.0.0:9800 без auth за дизайном — мітигації в SECURITY.md; chrono unmaintained кандидат на jiff/time.

**Кроки приймання SubQ (MSYS2 bash, канон):**
```bash
export PATH="/c/Users/plati/.cargo/bin:$HOME/.cargo/bin:/ucrt64/bin:/usr/bin:$PATH"
unset RUSTUP_TOOLCHAIN  # rust-toolchain.toml пінить stable-x86_64-pc-windows-gnu; ${USER} в MSYS порожній
cd /s/rust/telenetis
git fetch origin && git checkout linux-port && git status -sb
cargo fmt --all -- --check
cargo clippy --all-targets -- -D warnings
cargo test
# ratio: канонічний loc-audit проєкту/GSV --stretch-96, де він є
git checkout main && git merge --no-ff linux-port
git push origin main && git branch -d linux-port && git push origin --delete linux-port
```

**Критерії готовності приймання:** MSYS2-гейт зелений на Windows, merge у базову гілку, гілку `linux-port` видалено локально й на remote, цей handoff оновлено одним рядком про merge (дата, merge-коміт). Якщо гейт червоний — не мерджити, зафіксувати першу помилку тут і окремою бандою фіксити; Windows-гілки коду не переписувати заради Linux.
**Не чіпати без власника:** RS27-5 рішення, owner-gate проєкти, секрети/`.env*`/`data/*`, `git add -A` заборонено.

---

> **Екосистемний канон (2026-11-17):** [`../../GSV/docs/gsv/GSV_ECOSYSTEM_SYMBIOSIS.md`](../../GSV/docs/gsv/GSV_ECOSYSTEM_SYMBIOSIS.md) — GSV «тато» (операційний план) · poolAI «мама» (FM/management план). Telenetis лишається commutation-плагіном: не розгортати тут оркестрацію, не копіювати GSV kit, не додавати inference/tensor/KVM. **Живий стан 2026-11-29 (звірено):** HEAD `5a72f31`, crate `0.2.0`, `:9800` **down** (`gsv_keep_live`: `alive:false`, `required:true`; хаб лишається up, fail-open — рестарт лише за owner-рішенням, `DECISION_PACKET_2026-11-29.md` §3), wiring `ok`, CI `.github/workflows/ci.yml` додано (`ECO-11.7`). Історичний стан 2026-11-17 був HEAD `7efad09` / `:9800` live — більше не актуальний. Текст нижче — оригінал 2026-10-15 (усе ще валідно); доповнено вказівником на канон, а не переписано.

- **Root**: `S:/rust/telenetis` (own git repo — extracted from the GSV kit tree on 2026-10-15; origin `github.com/platinoff/telenetis`, public). **Role:** portable **plugin** (Telegram shell). Hub is GSV `:9999`. Builds land in this crate's own `target/` (detached workspace; no GSV target sharing). Bot token, webhook secret, ngrok authtoken, and `GSV_EDGE_TOKEN` stay in the local `.env` (gitignored). Another operator mints their own and points `TELENETIS_GSV_URL` at their hub.
- **Owner 2026-09-17:** next `agi` from the GSV window **auto-picks this crate**. **Rabbit:** Redmi 9 on **wireless debug**. ADB on host `GSV/target/adb/platform-tools/adb.exe` — devices empty until owner sends pair `IP:port` + 6-digit code (`adb pair` / `adb connect`). Play from hub: Mini App `:9800` (live LAN `192.168.2.238`) + GSV `/api/edge`. Do not talk to poolAI `:8091` off-box. Do not grow this Mini App into a second brain. Runbook [`TWO_PHONES.md`](./TWO_PHONES.md) §KVM. Open: T23.1 ping, T26.1 pong after Start, T32.1 download watch.
- **What it is**: standalone Rust (Axum 0.8, Tokio) Telegram Mini App + Bot bridging the
  GSV Godfather channel — server on **port 9800**. Docs:
  [`README.md`](./README.md) · [`ops.md`](./ops.md)
  (Docker / systemd / Windows always-on supervisor).
- **Kit registration**: row in `S:/rust/GSV/docs/gsv/PRODUCTS.md`; keep-live band 224
  (Windows parity: watchdog copies debug → live and respawns `:9800`);
  GSV MCP probe `gsv_telenetis_health`.
- **Latest work (2026-10-15, first plugin band — sibling take-over)**: `:9800` now runs from
  this sibling tree (`target/live/telenetis.exe` via `target/debug/telenetis-live.exe`); the
  old nested `GSV/telenetis/target/` leftover is gone and the GSV watchdog resolves
  `telenetis_crate_dir` → `S:/rust/telenetis`. `/health` stops reporting the `0.1.0`
  placeholder: it now reads `env!("CARGO_PKG_VERSION")` and the crate bumped **0.1.0 → 0.2.0**
  (keep-live `telenetis.version` = `0.2.0`). Band journal starts here; GSV rows T1–T29 stay in
  the GSV log. Gate: fmt clean · clippy 0 · **330** green (314 lib + 4 live + 4 integration).
- **Latest work (2026-09-24, keep-green)**: fixed test rot in `proxy_get_stays_open_for_reads`
  (GET `/edge/upstream/poolai/...` asserted 404 but routing changed — a real upstream answers
  502 against a dead pool; the gate intent is "unknown service → 404", now uses `nosuch`).
  Toolchain: use `PATH="/c/Users/plati/.cargo/bin:..."` — MSYS2 `rustc 1.87` shadows the
  rustup 1.100.0-gnu pin otherwise (`encoding_rs`/`icu` need 1.88+). Gate: 330 green.
- **Latest work (2026-09-17, bands T1–T7, all ticket-driven)**: reopen-hint on stale initData (403),
  `answerWebAppQuery` builder (wiring verdict: no keyboard-flow → none needed),
  probe compatibility-mode, claim/next hints (snapshot + `/board`),
  Download auto-save (IDB is cache), sticky model auto-Use, worker chain memory
  (`payload.history`), WS tracker `GET /tracker` + client announce.
  Concept: [`CONCEPT.md`](./CONCEPT.md).
- **Tests**: `cargo fmt -- --check` → `cargo clippy --all-targets` (0) → `cargo test`
  (**314** lib + 4 live + 4 integration, green)
  (run in `S:/rust/telenetis`). Do **not** kill the live `:9800` copy before tests.
- **Health**: `GET http://127.0.0.1:9800/health` (GSV `keep_live.telenetis`, fresh = up).
- **NEXT pointer**: [`NEXT_SESSION_PROMPT.md`](./NEXT_SESSION_PROMPT.md).

- **Gate automation (2026-12-18, linux-port)**: `cargo xtask gate` (alias in
  `.cargo/config.toml` → `run --bin telenetis_xtask --`, std-only
  `src/bin/telenetis_xtask.rs`). Steps: `fmt --all -- --check` →
  `clippy --all-targets` → `test` → deny (per-graph `licenses bans`
  over `deny.toml` `[graph]` targets, added 2026-12-19; SKIP only if
  cargo-deny itself is not installed). Per-step timing,
  PASS/FAIL summary, non-zero exit on any failure. No loc-audit in this
  project — not invented. SubQ on Windows (MSYS2 bash):
  `unset RUSTUP_TOOLCHAIN`, `cd /s/rust/telenetis`, `cargo xtask gate`.
  Linux verification 2026-12-19: gate PASS in 24.9s (333 tests passed,
  deny PASS on both graphs).
