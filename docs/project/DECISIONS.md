# Project decisions

## 2026-12-10 — Desktop Chromium profile import uses portable data only

The agent already had source discovery and copy primitives, but the product had
no desktop entry point. The new local-only dialog discovers Chrome, Edge, Brave
and Chromium profiles, creates a fresh PiBrowse identity per selected source,
chooses a compatible host-OS persona, and copies portable history/bookmarks/site
storage without changing the source. Source-key encrypted cookies, passwords
and related files are deliberately skipped and counted in the result; proxies
are not inferred or copied. A failed source is shown as a partial result and
does not stop later sources. The flow is covered by pure TypeScript tests and a
real-browser preview at desktop and 390px widths. Team profiles remain out of
scope because their sealed proxy/data path needs a separate server workflow.

## 2026-12-10 — Reconcile parity inventories with the shipped workflow

The competitor gap tables had drifted: several rows still said that window
sync, cookie warm-up, saved templates, profile stages, CSV/profile operations,
batch proxy checks, team security, virtualization and exit consistency were
missing even though the current UI and agent implement them. The reverse error
also existed for Chrome/Edge/Brave import: the agent IPC exists, but no desktop
workflow exposes it. `docs/08-competitors.md` and `docs/16-parity-and-beyond.md`
now distinguish user-facing completion from agent-only primitives, preserve the
remaining gaps, and use source paths that exist. This is a documentation
reconciliation; no feature behavior or competitor scope was changed.

## 2026-12-10 — Standalone CLI follows the proxy exit timezone

The desktop launch path already resolved timezone/country/location through
`Agent::resolve_exit`, while `fury-agent launch` still hardcoded
`Europe/Berlin`. That was a reachable identity mismatch for anyone using the
CLI with a non-European proxy. The CLI now reuses the same resolver through the
same upstream before deriving the persona. Explicit `--timezone` remains an
operator override; an absent or invalid checker answer logs a warning and uses
UTC rather than a fabricated local zone. No second checker, direct fallback or
database change was added.

## 2026-12-01 — Official PiBrowse Fork in the existing local directory

The user asks to create GitHub repositories, synchronize local source and keep
official Fork relationships, and explicitly includes both Fury and PiBrowse.
The authenticated account is `a5116107`. The official PiBrowse repository is
`aronhy/pibrowse`, not `furyteamtop/fury-antidetect-browser`: historical code
attribution does not change the requested repository's official upstream.

Create `https://github.com/a5116107/pibrowse` through GitHub's Fork API. The API
confirms `fork=true`, both parent and source `aronhy/pibrowse`, public visibility
inherited from the public source, and owner write/admin rights. Disable GitHub
Actions before source pushes; no CI, Pages, release, package or deploy requested.

The existing requested local directory was empty and not inside another Git
repository. Initialize only that directory, fetch the owned Fork and official
main, and materialize the original commit in place. Initial local/main,
origin/main and upstream/main are all
`c89bd5d9912a4da1c78cbb75ba042d3b541d59a0`. No second clone/worktree or assumed
local customization is created. Fury's customized source stays in its own Fork.

`origin` is the owned repository, `upstream` is the official fetch/review source
with an intentionally invalid push URL; default pushes go to origin. This first
custom commit records delivery policy only. Preserve license/NOTICE and all
runtime behavior. Push without rewriting history and verify actual remote tip
equality; a configured remote alone is not proof of synchronization. The user
request does not authorize automatic upstream merging, application deployment,
background synchronization jobs or signing identities.

Initial owned main upload and actual remote SHA comparison pass; official
application content stays byte equivalent to the recorded source, with only
delivery documentation added. GitHub Cargo.toml blob matches the local object;
plain push dry run is up-to-date, and the GitHub CLI default is the owned Fork.
README now distinguishes this maintained source from upstream binary downloads.
Final notes sync to the same main branch; no build or installed-runtime claim.
