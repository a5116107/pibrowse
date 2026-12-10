# Project decisions

## 2026-12-10 — Current delivery targets Windows only

The user narrowed the active environment requirement to Windows; other
environments are not needed for the current delivery. Keep existing macOS/Linux
code, documentation, and historical results intact. Defer Intel Mac builds and
the macOS self-hosted runner without marking either complete. Limit ongoing
runtime acceptance and the 28–48 additional real-machine persona target to
Windows. Windows work such as the EV signing dependency remains in scope.

## 2026-12-10 — Use DB-IP City Lite as an optional local MMDB

Choose the monthly DB-IP City Lite MMDB under CC BY 4.0, with attribution to
DB-IP, as the optional local source for country, city, and coordinates. Its
Lite edition has lower coverage and accuracy than the full database, has no
timezone field, and provides approximate coordinates. Keep the configured
checker as the source of the exit IP and IANA timezone, and let existing
per-field fallback fill missing values. The user supplies the downloaded file
path. Do not bundle the database or fetch it in the background; update by
manually replacing the file. The application does not store a provider token or
fetch data at runtime.
Source, fields, license, and distribution strategy are selected; downloading
and loading the file on Windows remains unverified.

## 2026-12-10 — Provider API import stays manual and uses the existing importer

The operator supplied fixed request shapes for 1024Proxy and BestGo and chose
manual extraction. The desktop exposes only these providers, validates region
and batch size, and builds each URL itself rather than accepting an arbitrary
address or storing provider credentials. Reqwest retains the host system proxy;
DNS answers are screened for private destinations only when PiBrowse would
connect directly, so a configured forwarder may resolve the provider itself.
Redirects and retries are disabled; response time and bytes are bounded, and
errors do not echo provider response text. Accepted entries use the existing
shared proxy parser and the existing local/team save path. The BestGo endpoint
uses HTTP, so the interface warns that proxy credentials in its response cross
that route. This feature does not run proxy checks, rotate a provider session or
display a session-expiry countdown. Network tests use a local fixture; live
provider behavior, quota and actual exit remain operator-side acceptance.

## 2026-12-10 — Keep Agent tests portable and remove dead runtime state

The Windows full-suite failures were test assumptions: Unix `sleep` is absent,
the `127.1` resolver shorthand is Unix-specific, and Windows probes PE version
resources instead of running `--version`. Tests now spawn a timed child copy of
the Rust test binary, check a Windows loopback IP literal, and use a malformed
PE fixture on Windows. The old unused project profile-count query and tunnel
peer copy were deleted; the soft-delete check exists only in test builds; Dock
fields remain available on macOS without Windows dead-code warnings. Cargo's
unused workspace `rust-version`/`repository` entries were also removed because
no member inherited them. Verification on this Windows host: full Agent suite
299 passed, 0 failed, 3 ignored; desktop suite 57 passed; Agent build has no
warnings. These changes do not alter proxy or mirror runtime behavior.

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

## 2026-12-10 — profile site history and cleanup

Show recent HTTP(S) origins from the existing History database without paths,
queries or fragments. Per-site cleanup requires confirmation and clears cookies
and origin storage, including Cache Storage, while preserving the shared HTTP
response cache and visit-history entry. Team access requires the server's
`export_cookies` and `launch` grants; the existing profile lock/upload lifecycle
keeps the cleaned team bundle synchronized. Maintenance launches do not restore
tabs, visit configured start pages, apply bookmark sets or load extensions.
