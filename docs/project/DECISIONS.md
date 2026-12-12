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

## 2026-12-11 — apply Chromium patches in dependency order during dry runs

`core/build/apply.sh --check` originally tested every patch against the same
unchanged source tree. That reported false conflicts for patches that depend on
earlier patches in `series`. Dry-run now replays the ordered patches into a
task-local temporary Git index, preserving the checkout and its real index.
`core/verify/test_apply_series.py` covers dependent patches, a real conflict,
source immutability and the pinned V8 apply path. On the Chromium 157 checkout,
the full series now checks cleanly: 47/47 patches plus the pinned V8 patch.

## 2026-12-11 — V8 Inspector does not evaluate Error.stack during previews

The first 0301 change protected `descriptionForError`, but a Windows run of the
exact V8 pin showed both console serialization and Runtime Error preview still
calling `Error.prepareStackTrace`. The second path was Inspector's generic
object preview, which automatically evaluates built-in getters. Native Error
`stack` is now treated as effectful in that preview path, and Error descriptions
read captured stack frames instead of evaluating the page getter. Custom Error
stack accessors remain unevaluated by the existing guard. A regression confirms
that Inspector console/preview do not invoke the formatter, normal page access
still does, and Error preview retains captured stack frames. Windows SDK
10.0.28000.2957 built `inspector-test`; the pinned regression passes 1/1. A full
Chromium 157 binary and `core/verify/verify-0301.py` remain unverified.
## 2026-12-11 — preserve native stack compatibility and validate ATL early

The broader exact-pin Inspector run passed 3/8 and exposed five compatibility
failures after the initial 1/1 result: the handwritten detailed-stack renderer
lost async continuations, used Inspector frame limits instead of the page limit,
and changed Error preview values into accessors. The replacement uses V8's
simple captured frames and its native call-site serializer through one debug
helper used by both Inspector readers. It does not invoke Error.prepareStackTrace
or write a formatted value back into the Error. Existing custom accessors remain
guarded; page reads after console/preview are now explicit regression checks.
This supersedes the earlier renderer/blanket-accessor approach. Rebuild and
expanded runtime tests are required before calling the replacement verified.

The full Windows chrome build also exposed missing ATL headers. The installed
setup.exe rejected --wait with exit 87; waiting with PowerShell Start-Process
-Wait allowed the VC.ATLMFC component install to finish with exit 0. vswhere now
finds the component, and MSVC 14.44.35207 has atldef.h plus x64 atls.lib. build.sh
checks both in the default selected toolset before icons or GN. A missing-toolset
fixture and a missing-ATL fixture stop early with exit 1; the latter names the
required component. This closes the missing-ATL prerequisite, not the full
Chromium browser acceptance. The six patch-applicator regressions also pass,
including preservation of staged/unstaged work, wrong-pin rejection, repeat
handling, dependency order, conflict reporting and scratch cleanup.

## 2026-12-11 — exact-pin compilation and verification inputs

A syntax-only compile using the generated Windows build flags caught V8's
strongly typed FixedArray length in the new stack helper. Iteration now uses
uint32_t and ulength().value(), matching this pin's native callers; the same
syntax command exits 0. The refreshed existing patch passes standard reverse
application and apply.sh --v8-only --check at the DEPS-pinned revision. Inspector
and full-browser runtime acceptance remain open while rebuilding.

The enhanced browser gate was executed against the installed, unpatched Fury
Chromium 158.0.8127.89. It correctly exits 1 (3/6): console and Error preview
each invoke the formatter once, and the custom result lacks captured frames.
Subsequent explicit reads still return the custom stack; the disposable browser
and profile were reclaimed. This is negative gate evidence, not acceptance of
the new Chromium 157 source. Verified build fixes 2289ffc and 06ebbe0 are now
on the owned origin/main; actual remote and local SHA equality was checked.

An attempt to obtain the optional official DB-IP City Lite database failed
before download during TLS handshake through the existing fixed system proxy.
Python reported SSL EOF; the independent curl page probe exited 35. No trusted
database or publisher digest was acquired, and partial download scratch was
removed. Keep real Windows MMDB loading pending on the data/network owner;
do not replace this with the unrelated v2rayN Country database or change the
application's manual-file/update policy.


## 2026-12-12 — expanded V8 Inspector regressions pass

The rebuilt Windows `inspector-test.exe` passes all eight focused tests at the
Chromium-pinned V8 revision `440c1c463e2e528c309af5067952e7b11631507f`:
`error-stack`, `error-stack-trace-limit`, `custom-error-stack`,
`error-stack-async`, `error-stack-explicit-resource-management`,
`error-preview-sideeffects`, `preview-sideeffects`, and
`get-properties-preview`. The run exits 0 with eight tests and zero failures.
This closes the compatibility failures from the first renderer approach; the
full Chromium 157 build and six-assertion browser gate remain required.


## 2026-12-12 — reuse original build path and OpenSSL Git transport

The build-script invocation through the H: workspace alias stopped in GN while
writing generated toolchain files. The existing S: alias is the recorded build
root. Running the same approved target from that root generated 36,354 targets
from 5,063 files and started the full 56,502-step Chromium build. The path
association is observed and repeatable; keep using S: for this build cache.

Git push and ls-remote through the configured Schannel backend both failed with
a premature TLS close. A read-only ls-remote using Git's OpenSSL backend
succeeded, and push plus remote-tip SHA verification then succeeded. Commit
`b6f2f1bb18b9d1089cf5e895e45098d479ac5d38` is on the owned `origin/main`; the
official upstream remote remains fetch-only.


## 2026-12-12 — normalize SUBST paths in Windows TypeScript checks

The checkout is reachable as both H: (its long Unicode path) and S: (the
existing short build alias). Ninja must run from S: because its Windows process
chdir rejects H:'s Unicode path, while Python resolves source files under H:.
`validate_tsconfig.py` previously called `os.path.relpath(H:\..., S:\...)`
and failed with `ValueError: path is on mount 'H:', start on 'S:'`. Canonicalizing
working, source, generated-directory and input-file paths with `os.path.realpath`
keeps them on one physical root without changing the computed relative paths.
The Windows `ts_library_test.py` suite passes 5/5; an H:/S: root fixture reports
all canonical roots on H: and computes both relative paths. Patch `0911` applies
in order; all 48 Chromium patches plus the pinned V8 patch pass the dry run.
The restarted full browser build has entered Ninja and is re-exercising the
TypeScript graph; browser build and 0301 runtime acceptance remain open.


## 2026-12-12 — Windows TypeScript action passes on the shared checkout

After patch `0911` canonicalized the H:/S: roots, the rebuilt Ninja graph ran
`//ui/webui/resources/cr_elements:build_ts` successfully at step 1464 of the
Windows Chromium build. Subsequent WebUI TypeScript actions continue to pass;
the earlier cross-drive `ValueError` did not recur. This closes that build
blocker. The complete `chrome` target remains in progress, and browser-level
0301 acceptance still requires its resulting binary.


## 2026-12-12 — normalize Windows SUBST paths in Dawn generation

The resumed Chromium 157 build reached Dawn's `generate-sources-gn.py` through
`S:` while Python resolved `DAWN_ROOT` to the physical `H:` path. Its
`os.path.relpath()` call raised `ValueError` across drive letters. Patch `0912`
canonicalizes `SCRIPT_DIR` with `os.path.realpath(__file__)`, so the derived
command and Dawn paths share one physical root. The pinned Dawn check and full
patch dry run pass, and the resumed Ninja log records
`//third_party/dawn/src/tint:generate_sources` completing at action 1007 before
the build continued beyond 5,397 actions. Eight isolated patch-applicator tests
pass, including correct pin enforcement and apply/recheck behavior. The complete
Chrome target and the six browser runtime assertions remain open.


## 2026-12-12 — normalize Windows SUBST paths in Inspector Protocol depfiles

The next Windows retry reached Inspector Protocol generation and failed when
`os.path.relpath()` combined the physical `H:` template paths with Ninja's `S:`
working directory. Patch `0914` resolves every source path and the working
directory with `os.path.realpath()` before building relative depfile entries.
The real S:/H: path fixture passes, the full 50-patch dry run passes with pinned
V8 and Dawn checks, and the patch applicator suite passes 8/8. The regenerated
Inspector Protocol action and full Chromium 157 runtime acceptance remain open.


## 2026-12-12 — keep desktop launchers aligned with their core versions

The existing desktop shortcut targets the installed Fury 0.7.3 manager. The
separate Fury Fork source is also 0.7.3 and pins Chromium 158. The current
PiBrowse source checkout is 0.5.5 and pins Chromium 157. The installed Fury
Agent reports Chromium 158 as current (`core_outdated=null`), so installing the
PiBrowse 157 core into Fury or redirecting Fury.lnk to the older PiBrowse shell
would break that version pairing. Preserve the Fury shortcut and all 18 current
profiles. Complete PiBrowse 157 build/runtime qualification first; change a
desktop entry only when its matching PiBrowse manager and data path are verified.


## 2026-12-12 — compare histogram inputs by physical Windows path

The resumed Windows Chromium build reached
`//chrome/browser/metrics:expired_histograms_array` and its checker rejected all
histogram inputs as out of sync. GN ran from the S: SUBST alias while Python
loaded `histogram_paths` from the physical H: path; `os.path.abspath()` kept the
two drive spellings distinct. Patch 0915 resolves expected inputs, generated
inputs and platform groups with `os.path.realpath()`. The focused generator
suite passes 8/8, the exact Ninja action passes 1/1, and all 51 Chromium patches
dry-run with the pinned V8 and Dawn checks. The full Chrome build and 0301
browser gate remain open.
