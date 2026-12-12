# Project state

<!-- resume:start -->
Task=Windows-only global acceptance; repo=pibrowse/main. Plan=docs/superpowers/plans/2026-12-10-profile-history-and-site-data.md; V8=docs/09-roadmap.md#0301.
Authorized=commit/push verified source to owned origin a5116107/pibrowse; upstream fetch-only. Local Windows app/core install and closing the one active browser environment are authorized. No PR/release/deploy/signing. Preserve AGPL/NOTICE and all 18 existing user profiles.
Build=Chromium 157.0.8103.39; V8 pin 440c1c463e2e528c309af5067952e7b11631507f. SDK 10.0.28000.2957 and ATL installed. Reuse S:/core/src/out/windows-x64.noindex. Dawn S:/H: paths fixed by 0912; Blink pools bounded by 0913; Inspector Protocol depfile paths fixed by 0914 after a second cross-drive failure at 588/34,720. Focused pool tests 2/2, apply-series tests 8/8, and full 50-patch dry-run plus pinned V8/Dawn checks pass. Latest Ninja run exited 1 at action 19,510/26,812; no process remains, and previous build-progress.log is stale. Bundled Python 3.11.9 path fix was active. Resume same cache with full output captured to build-progress.log to identify the failing action. Then fix it and run verify-0301.py. Installed 158.0.8127.89 negative gate 3/6; Chromium 157 acceptance remains open.
Desktop=OneDrive/桌面/Fury.lnk targets Fury 0.7.3, which requires core 158. PiBrowse 0.5.5 requires 157; its Windows shell and NSIS 0.5.5 package are built under target/release but not installed. Fury shell/two agents live; 13 Chrome processes map to one profile directory. Read-only DB has 18 profiles; every profile's Last Version marker is 158.0.8127.89. PiBrowse profile/proxy columns match, and newer Android/proxy-pool tables must be retained. Do not replace shared core 158 with 157 or redirect the shortcut; Chromium 157 sees a higher-version user-data marker and downgrade compatibility is unproven. Keep all 18 profiles/caches. Desktop update requires a 158-compatible PiBrowse core or a separately approved data-migration route.
V8=Exact-pin syntax compile, rebuilt inspector-test, expanded tests 8/8. TypeScript tests 5/5; patch 0911 fixes H:/S: canonical paths and cr_elements build_ts passed at action 1464. Dawn and V8 pinned dependency checks pass.
Apply=dependency-ordered dry run and pinned V8/Dawn paths; isolated tests cover ordering, workspace preservation, real conflict, wrong pins, repeat apply and scratch cleanup.
Site-data=code/build/tests and installed-core origin cleanup smoke pass. Desktop UI→Tauri→Agent remains open: isolated GUI launch denied before start; do not retry equivalent forms or use user profiles.
Other waits=Windows personas: contributors; EV: release owner; MMDB: data/network owner (official download TLS handshake fails through fixed proxy); supplier exit: operator. Mac deferred. Delivery=owned origin/main; verify local/remote tip after each push using OpenSSL. Keep core/src/out cache and core/_bad_scm evidence.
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
  the only local Country.mmdb is from v2rayN, and that probe was blocked by host
  policy. An official DB-IP download and page probe on 11.12.2026 both failed
  during TLS handshake through the existing fixed proxy (Python SSL EOF and
  curl exit 35). No database or verified publisher digest was obtained. Supply
  a trusted City Lite file or restore access to the official download host.
- Docs cleanup (10.12.2026): removed a duplicated Local API note from
  `docs/02-fingerprint-surface.md`; exact-text search now returns one match,
  `git diff --check` passes, and commit `ac6101e` is confirmed on `origin/main`.
- Competitor captures on the Windows host are retained only under the ignored
  `tools/detect-suite/baselines/` path. The 1.33 GiB Camoufox cache and the
  fingerprint-chromium 150 ZIP/extraction are reusable under `%LOCALAPPDATA%\PiBrowse\ResearchBrowsers`.
- Current runtime and platform acceptance is Windows x64 only. Existing macOS
  code and results are preserved; Intel Mac and macOS runner work is deferred,
  not complete. The live Windows waits are listed in the resume checkpoint;
  the roadmap retains its three Windows/general unchecked items and two deferred
  macOS items without relabeling them as done.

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
