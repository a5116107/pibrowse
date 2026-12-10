# Project state

<!-- resume:start -->
Task=Supplier-API-import;status=local-complete/external-waits;scope=manual providers through the existing importer + confirmed dead-code/test-fixture cleanup;repo=pibrowse/main.
User authorized both official forks and ongoing local commit/push to owned origin; owner=a5116107. origin=a5116107/pibrowse; upstream=aronhy/pibrowse (fetch only); base=c89bd5d9912a4da1c78cbb75ba042d3b541d59a0.
No Pages/PR/release/deploy/signing; AGPL/NOTICE retained. Earlier fork sync and Chromium import remain delivered.
Provider shapes are user-supplied 1024Proxy/BestGo; manual only; no credentials/arbitrary URL; system proxy retained; direct DNS checked; redirect/retry disabled; 20s/256KiB bounds; shared parser/storage; errors redacted.
Latest checks: frontend build/58 tests; fury-desktop 57 tests/check; shared proxy parser 14 tests; fury-agent build without warnings/full tests 299 passed, 0 failed, 3 ignored.
Preview: both provider samples saved; Chinese network error; 390px modal 366.6px with no horizontal overflow. No live request, quota use, credentialed extraction or exit check.
Removed unused runtime code and platform-scoped fields; obsolete identifiers grep clean. Agent stand-in/probe/relay tests now match Windows behavior.
Host review rejected removal of task-owned test scratch: `%TEMP%/fury-probe-test` (1 file/17B), `%TEMP%/fury-probe-test-269932` (1 file/19B). Owner=host; release=host permits exact removal; no alternate cleanup.
Next: operator manually extracts via Proxies > Import proxies > Provider API, then Check all; owner=operator; release=redacted result and observed exit. No auto-fetch/retry.
Global frontier=7 external waits: competitor samples; Intel Mac; macOS runner; V8 0301 source/design; physical persona captures; GeoIP license/update choice; EV cert. Keep each open until its input/decision and named check arrive.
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
- Global roadmap has 7 remaining environment/decision dependencies recorded in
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
