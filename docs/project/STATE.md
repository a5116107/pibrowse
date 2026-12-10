# Project state

<!-- resume:start -->
Task=Supplier-API-import + Desktop-code-splitting + competitor captures;status=local-complete/external-waits;scope=providers, dead-code cleanup, lazy pages/locales, Camoufox/fingerprint-chromium;repo=pibrowse/main.
User authorized both official forks and ongoing local commit/push to owned origin; owner=a5116107. origin=a5116107/pibrowse; upstream=aronhy/pibrowse (fetch only); base=c89bd5d9912a4da1c78cbb75ba042d3b541d59a0.
No Pages/PR/release/deploy/signing; AGPL/NOTICE retained. Earlier fork sync and Chromium import remain delivered.
Providers: user-supplied 1024Proxy/BestGo, manual; no credentials/arbitrary URL; system proxy; direct DNS checked; no redirects/retries; 20s/256KiB; shared parser/storage; errors redacted.
Latest: desktop 60/60; entry 409.03 kB/gzip 133.21 (base 2,286.92; warning gone); zh startup verified. Camoufox159 + fingerprint-chromium150 captures, nine contexts each; gates show Camoufox locale/canvas/scrollbar and Chromium Widevine findings. Rust desktop57/check, parser14, agent299 pass/0 fail/3 ignored; build clean.
Preview: provider samples saved; Chinese network error; 390px modal 366.6px/no overflow. No live supplier request, quota use, credentials or exit check.
Removed unused runtime code and platform-scoped fields; obsolete identifiers grep clean. Agent stand-in/probe/relay tests now match Windows behavior.
Host blocked cleanup of `%TEMP%/fury-probe-test` (17B), `fury-probe-test-269932` (19B) and empty `playwright-artifacts-OISDTy` (0B). Owner=host; release=permit exact removal; no alternate cleanup.
Next: operator manually extracts via Proxies > Import proxies > Provider API, then Check all; owner=operator; release=redacted result + observed exit. No auto-fetch/retry.
Frontier=6 waits: Intel Mac/build (maintainer); macOS runner (owner); V8 0301 source/design (core team); real personas (contributors); GeoIP data/license/update (project owner); EV certificate (release owner). Each needs its named resource, decision, or check.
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
- Local GeoIP MMDB path support already exists in `agent/src/geoip.rs` and is
  used by both proxy checks and exit resolution. No licensed database is shipped
  or updated by the app; the IP itself still comes from the configured checker.
- Competitor captures on the Windows host are retained only under the ignored
  `tools/detect-suite/baselines/` path. The 1.33 GiB Camoufox cache and the
  fingerprint-chromium 150 ZIP/extraction are reusable under `%LOCALAPPDATA%\PiBrowse\ResearchBrowsers`.
- Global roadmap has 6 remaining environment/decision dependencies recorded in
  the resume checkpoint; do not close them without their stated evidence.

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
  Windows/Linux runtime support or a working installed PiBrowse application.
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
