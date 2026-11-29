# Telenetis — Next Session Prompt

> **Екосистемний канон (2026-11-17):** [`../../GSV/docs/gsv/GSV_ECOSYSTEM_SYMBIOSIS.md`](../../GSV/docs/gsv/GSV_ECOSYSTEM_SYMBIOSIS.md). Telenetis — commutation-плагін; глобальні правила — GSV `AGENTS.md` · `GSV_AGI_PATH.md`. Живий стан 2026-11-29: `:9800` **down** (fail-open; рестарт — owner-рішення), HEAD `5a72f31`, wiring `ok`, CI `.github/workflows/ci.yml` додано. Доповнено вказівником, не переписано.

**Owner product pick: telenetis** (next `agi` in the GSV window skips AskQuestion).

0. Keep-live GSV `:9999` (up) + цей `:9800` (зараз down, fail-open — не піднімати без owner go). Redmi 9 = Wi-Fi debug rabbit.
   Host ADB: `S:/rust/GSV/target/adb/platform-tools/adb.exe` (`adb devices` is
   empty until pair). Owner: Developer → Wireless debugging → pair by code →
   send IP:port + 6 digits. Then `adb pair` + `adb connect` → screenshots / taps
   / logcat from the hub. Never `:8091` off-box. Never a second GSV.
1. `cargo test` in `S:/rust/telenetis` — keep green (314+4+4); check
   `GET /health` on `:9800` (crate semver, now `0.2.0`) and GSV `keep_live.telenetis` row
   (MCP `gsv_telenetis_health`; watchdog respawns from this sibling tree).
2. Gates needing owner/phones (do NOT code around): token rotate
   (`t-1789606660639448500`), group ownership (`t-1789606667836911200`),
   phone verify — worker-controls, tensor PoC, P2P byte measure, compat probe.
   Two phones in the chat only after a green emulator
   (`cargo test --test phone_emulator`), following
   [`TWO_PHONES.md`](./TWO_PHONES.md) (watch
   `/api/edge/tracker/status` while they tap).
3. Follow-ups: host-side chat sessions (poolAI repo, payload already supports
   `history`); Bot API 10.x origin-hardening watch vs tunnel URL (CONCEPT §1).
4. One commit in **this** repo (`S:/rust/telenetis`, own git repo since 2026-10-15),
   then `git push origin main`. Message style: `# Telenetis: <what>`; no `git add -A`,
   no `data/*` staging.

Sources: [`HANDOFF_NEW_SESSION.md`](./HANDOFF_NEW_SESSION.md) ·
[`ops.md`](./ops.md) · [`README.md`](./README.md) ·
[`CONCEPT.md`](./CONCEPT.md).
