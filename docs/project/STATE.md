# Project state

<!-- resume:start -->
Task=Windows-only PiBrowse profile history/site cleanup;repo=pibrowse/main;evidence=code/tests/build + installed-core CDP smoke passed;desktop UI→Tauri→Agent flow open.
Plan=docs/superpowers/plans/2026-12-10-profile-history-and-site-data.md. Windows x64 only; macOS/Intel work deferred.
User authorized commits/push to origin=a5116107/pibrowse; upstream=aronhy/pibrowse fetch-only. No PR/release/deploy/signing; preserve AGPL/NOTICE.
Site cleanup live smoke (2026-12-11): disposable installed Fury core profile cleared cookies/localStorage/IndexedDB/Cache Storage/Service Worker; shared HTTP cache and History row retained. Full app UI/IPC flow still open. Active desktop has 9 user profiles; never test against them. FURY_HOME isolates Agent, not WebView2. Release condition=isolated Windows GUI session/runner.
Task-owned smoke script/profile and prior 17B/19B temp fixtures removed. Worktree main was clean before these plan/state edits; origin/main matched e078ce1.
Other open external waits: V8 0301 needs pinned Inspector source/design; 28–48 measured Windows personas need contributors; EV signing needs release-owner certificate; GeoIP needs trusted DB-IP City MMDB and permitted local file. Supplier API live response/exit is operator validation; no live request made. Intel Mac/macOS deferred.
Next=No other Windows roadmap item is locally executable with current inputs. Waits: host runner permits isolated Tauri/WebView2 UI test or provides a separate Windows desktop session; V8 team supplies/reviews a patch against pinned 440c1c463e2e528c309af5067952e7b11631507f and Windows build path; contributors submit measured personas; release owner provides EV certificate; host/network supplies trusted DB-IP City MMDB. Supplier live response remains operator validation. Do not repeat blocked GUI launches, attach to user's active GUI, or use nine user profiles. Mac items remain deferred.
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
