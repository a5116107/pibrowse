# Project state

<!-- resume:start -->
Task=Windows site history cleanup + roadmap;repo=pibrowse/main. Plan=docs/superpowers/plans/2026-12-10-profile-history-and-site-data.md.
Site cleanup code/tests/build + installed-core CDP smoke pass (2026-12-11): origin storage cleared; HTTP cache/history retained. Desktop UI→Tauri→Agent open; active desktop has 9 profiles. Do not use them; UI flow needs isolated Windows GUI (FURY_HOME does not isolate WebView2).
V8 0301: core/verify/verify-0301.py added. Repo Chromium 157.0.8103.39 pins V8 440c1c463e2e528c309af5067952e7b11631507f. Installed Fury Chromium 158.0.8127.89 repros prepareStackTrace in console and Error preview; 1/3 pass, expected failure, not 157 build evidence.
Waits: V8 patch/build against pin; Windows measured personas from contributors; EV certificate from release owner; trusted DB-IP City MMDB. Supplier live exit check awaits operator; none made. Mac work deferred.
Authorized: commit/push to user fork origin=a5116107/pibrowse; upstream fetch-only. No PR/release/deploy/signing; preserve AGPL/NOTICE.
Progress=Chromium 157 and V8 pin 440c1c463e2e528c309af5067952e7b11631507f are checked out; gclient sync completed with UTF-8/local toolchain. V8 0301 patch is in core/patches/v8/ and reverse-applies to the exact pin; regression cases are added. GN/build is blocked: host SDK 10.0.26100.0 lacks required 10.0.28000.0/debugging tools; memory is low. Inactive out/win-x64-0301 remains because cleanup was policy-rejected; core/_bad_scm is retained failure evidence. Next=matching SDK/debug host, then exact V8 Inspector test and 157 browser verify. Keep 158 runtime evidence separate. Desktop UI/personas/EV/GeoIP remain external waits; no GUI/profile interaction.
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
