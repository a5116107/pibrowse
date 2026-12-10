# Project state

<!-- resume:start -->
Task=Windows-only + profile site history/data cleanup;status=code/tests/build verified, live app flow open;repo=pibrowse/main.
Plan=docs/superpowers/plans/2026-12-10-profile-history-and-site-data.md.
Windows x64 is the only current acceptance target. Preserve other OS code/results; Intel Mac build and macOS runner are deferred, not complete.
User authorized local commits/push to origin; origin=a5116107/pibrowse; upstream=aronhy/pibrowse fetch-only; base=c89bd5d9912a4da1c78cbb75ba042d3b541d59a0. No PR/release/deploy/signing; retain AGPL/NOTICE.
GeoIP: DB-IP City Lite MMDB selected, CC BY 4.0 with attribution; manual monthly replacement; no bundled/auto-download data. No timezone field: checker supplies exit IP/IANA zone. Source policy and 15-language hint updated.
Verify: desktop build 409.04 kB (gzip 133.26); locale/link/diff/state checks pass. Prior desktop60/Rust57+14+299 and nine-context captures retained. GeoIP 2/2. Docs duplicate removed; ac6101e origin-verified.
GeoIP live: official DB-IP HEAD failed TLS/SChannel after CONNECT. Local v2rayN Country MMDB is a different dataset. Host policy rejected the direct-load probe before execution; no artifact. Wait for trusted DB-IP City MMDB and permitted read path; owner=host/network.
Provider API is manual (1024Proxy/BestGo); no live supplier request, quota use, credentials or exit check. Temp cleanup of %TEMP%/fury-probe-test (17B), fury-probe-test-269932 (19B), empty playwright-artifacts-OISDTy (0B) was blocked by host policy; owner=host, release=permit exact removal.
Current waits=4: V8 0301 source/design (core team); 28–48 real Windows personas (contributors); Windows EV certificate (release owner); GeoIP Windows file load (host/network). Deferred=Intel Mac build/macOS runner. Other waits: supplier live result/exit (operator); exact temp cleanup permission (host). Next=Windows profile-history UI/CDP flow in the linked plan (host runner must allow safe cleanup of its exact temporary fixture); the team permission/lock/upload route is implemented. Then continue Windows MMDB load after trusted TLS/local file and the listed external waits.
Profile history/site cleanup: Agent, local/team Tauri IPC, permission gate, maintenance launch and all 15 language dictionaries implemented. Rust Agent 309 passed/3 ignored, Tauri 58, desktop 60, Windows checks and production build pass. The isolated installed-browser smoke was rejected by the host runner before execution; no temporary profile was created. Only the in-app Windows click flow and live core behavior remain. See the linked plan for exact acceptance and release condition.
<!-- resume:end -->

## Goal and acceptance

- CLI launch must follow the effective proxy exit timezone through the existing
  checker; explicit `--timezone` wins and failed/missing/invalid IANA detection
  falls back to UTC with a warning. No new proxy route or checker is introduced.
- Verification: focused Rust tests, agent build/check and static diff review;
  real browser launch remains environment-dependent.

- Local Chrome/Edge/Brave/Chromium import must create fresh local identities,
  leave the source untouched, report encrypted files, and continue after one
  source failure. Proxies remain a separate explicit setup step.
- Verification: TypeScript build/tests, Tauri cargo check, agent import tests,
  pure flow tests and real-browser preview at desktop/mobile widths.
- Desktop cold-load splitting is now delivered: the common entry fell from
  2,286.92 kB to 409.03 kB (gzip 687.19 to 133.21 kB), with lazy secondary
  screens and per-language chunks. `npm test` passes 60/60 and `npm run build`
  completes without the oversized-chunk warning. A browser loaded the saved
  Chinese locale at startup and the locale module returned the Chinese label;
  authenticated/local-profile flows still require the app backend and were not
  exercised in this preview.
- Local GeoIP MMDB path support already exists in agent/src/geoip.rs and is
  used by both proxy checks and exit resolution. DB-IP City Lite is selected
  for country/city/coordinates under CC BY 4.0; lower coverage/accuracy and
  approximate coordinates are disclosed. Manual replacement, attribution and
  checker-supplied IANA timezone are documented. No database is
  bundled or auto-downloaded. `cargo test -p fury-agent geoip::tests -- --nocapture`
  passes 2/2 path/error tests. Live DB-IP Windows loading remains unverified:
  the only local Country.mmdb is from v2rayN, and the direct probe was blocked
  by host policy before execution.
- Docs cleanup (10.12.2026): removed a duplicated Local API note from
  `docs/02-fingerprint-surface.md`; exact-text search now returns one match,
  `git diff --check` passes, and commit `ac6101e` is confirmed on `origin/main`.
- Competitor captures on the Windows host are retained only under the ignored
  `tools/detect-suite/baselines/` path. The 1.33 GiB Camoufox cache and the
  fingerprint-chromium 150 ZIP/extraction are reusable under `%LOCALAPPDATA%\PiBrowse\ResearchBrowsers`.
- Current runtime and platform acceptance is Windows x64 only. Existing macOS
  code and results are preserved; Intel Mac and macOS runner work is deferred,
  not complete. The roadmap checkpoint lists four current Windows/general waits.

- Create a real official PiBrowse Fork and keep this existing local directory
  synchronized with its owned source branch. The user also authorized the Fury
  Fork; it is a separate repository, never a source replacement for PiBrowse.
- GitHub confirmed `fork=true`, parent/source `aronhy/pibrowse`, public visibility
  inherited from upstream, and write/admin rights for `a5116107`.
- Local `main` tracks `origin/main`; default pushes target the owned Fork.
  `upstream` is for fetch/review and has an intentionally invalid push URL.
- Original source baseline is `c89bd5d9912a4da1c78cbb75ba042d3b541d59a0`.
  Fork documentation remains intact; the current CLI slice is limited to
  exit-timezone resolution and does not change the relay protocol or storage.
- Verification: Git ancestry/ref checks, documentation diff/link checks and
  actual remote SHA equality. This source synchronization does not establish
  Windows runtime support or a working installed PiBrowse application; Linux
  runtime support is outside the current delivery scope.
- Initial owned source push and remote comparison passed. GitHub contents API
  `Cargo.toml` blob equals the local blob. Default Git and GitHub CLI targets
  point to this owned Fork; plain push dry run reports Everything up-to-date.

## Delivery boundary

- User authorization covers creation/Fork and source upload for this repository.
  Verified task changes are committed and pushed to the owned tracked branch.
- Preserve official history and local changes; no force push or blind upstream
  replacement. Adopting upstream code needs compatibility review, not just fetch.
- Do not upload ignored builds, Chromium checkouts, profiles, databases, caches,
  local configuration or credentials. Keep original AGPL/attribution obligations.
- GitHub Actions remain disabled for this new Fork: CI, Pages, releases,
  publication, deployment and signing are separate from source synchronization.
- See [DECISIONS.md](DECISIONS.md) for the confirmed Fork and initialization facts.
