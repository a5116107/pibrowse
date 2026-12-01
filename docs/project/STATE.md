# Project state

<!-- resume:start -->
Task=GitHubFork/source-sync;scope=PiBrowseonly;oneexistingcheckout/main.
UserconfirmedbothFuryandPiBrowse2026-12-01;owner=a5116107.
origin=https://github.com/a5116107/pibrowse.git(publictrueFork).
upstream=https://github.com/aronhy/pibrowse.git(fetchonly,pushdisabled).
Officialbasec89bd5d9912a4da1c78cbb75ba042d3b541d59a0;initiallocal/fork/upstream
tipsidentical. Existingdirectorywasempty;initialized/fetchedinplace,noextraClone.
Onlydeliverydocsadded;noapplicationchanges,dependencyinstall,buildorlaunch.
Actionsdisabled;noPages/PR/release/deploy/signing. AGPL/NOTICEretained.
Ownedmainpushed;actualremoteSHAequal,plainpushdryrunEverythingup-to-date.
GitHubforkparent/default/actions+Cargo.tomlblob verified;finaldocs syncsamebranch.
<!-- resume:end -->

## Goal and acceptance

- Create a real official PiBrowse Fork and keep this existing local directory
  synchronized with its owned source branch. The user also authorized the Fury
  Fork; it is a separate repository, never a source replacement for PiBrowse.
- GitHub confirmed `fork=true`, parent/source `aronhy/pibrowse`, public visibility
  inherited from upstream, and write/admin rights for `a5116107`.
- Local `main` tracks `origin/main`; default pushes target the owned Fork.
  `upstream` is for fetch/review and has an intentionally invalid push URL.
- Original source baseline is `c89bd5d9912a4da1c78cbb75ba042d3b541d59a0`.
  Changes in this delivery are documentation only. Original license, NOTICE,
  source history, runtime endpoints and update behavior remain unchanged.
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
