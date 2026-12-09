# Project state

<!-- resume:start -->
Task=CLI-exit-timezone;scope=PiBrowse agent only;one existing checkout/main.
UserconfirmedbothFuryandPiBrowse2026-12-01;owner=a5116107.
origin=https://github.com/a5116107/pibrowse.git(publictrueFork).
upstream=https://github.com/aronhy/pibrowse.git(fetchonly,pushdisabled).
Officialbasec89bd5d9912a4da1c78cbb75ba042d3b541d59a0;initiallocal/fork/upstream
tipsidentical. Existingdirectorywasempty;initialized/fetchedinplace,noextraClone.
Fork sync remains complete; this slice changes only the standalone CLI timezone resolution and tests/docs.
Actionsdisabled;noPages/PR/release/deploy/signing. AGPL/NOTICEretained.
CLI-exit-timezone local acceptance: 4 timezone tests pass; cargo check --locked passes.
Diff review: resolver uses the launch upstream; checker request/data asserted locally.
No real browser launched; formatting check reports repository-wide pre-existing drift.
Behavior commit 1dcb38d and state-sync commit ede2446 pushed to owned origin/main.
Post-push fetch confirmed matching local/remote tips; index and worktree clean.
Task complete for this slice; worktree/index clean; no external wait.
<!-- resume:end -->

## Goal and acceptance

- CLI launch must follow the effective proxy exit timezone through the existing
  checker; explicit `--timezone` wins and failed/missing/invalid IANA detection
  falls back to UTC with a warning. No new proxy route or checker is introduced.
- Verification: focused Rust tests, agent build/check and static diff review;
  real browser launch remains environment-dependent.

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
