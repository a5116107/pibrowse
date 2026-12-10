# Profile Site History and Site Data Controls

## Goal and accepted behavior

Show recent sites visited by a Windows profile and let an operator clear the
selected site's stored data after an explicit confirmation. History stays in
the existing Chromium database; no runtime listener, second history store,
network route, telemetry, migration or retention job is added.

- Read `Default/History` read-only. Return up to 200 unique HTTP(S) origins,
  grouped from at most 2,000 recent URL rows. Show the latest title, summed
  visit count and latest visit time. Never return URL paths, queries, fragments,
  cookie values or page contents.
- A missing history database is empty. Corrupt, locked or unreadable history is
  an error with retry and is never rewritten.
- Site cleanup accepts only a canonical origin present in the profile's recent
  history. It clears cookies, file systems, IndexedDB, local storage, Service
  Workers, Cache Storage and WebSQL. It retains the shared HTTP response cache
  and the visit-history entry. A live page can recreate site data.
- A stopped profile is opened only as an invisible maintenance session: no
  restored tabs, configured start pages, extensions or bookmark writes. It is
  closed after the action, including errors. An already-open profile stays
  open; cleanup requires its CDP endpoint.
- Team history and cleanup are shown only when the server grants both
  `export_cookies` and `launch`. Tauri checks those grants, uses the existing
  profile lock, and closes/uploads a profile it opened. Changes to an already
  open team profile upload when the operator closes it.

## Delivery status

1. **Agent history read — implemented and verified.** Read-only SQLite query,
   origin redaction, HTTP(S) filtering, per-origin grouping, recency, 200-origin
   cap, missing and corrupt database handling are covered by eight Windows
   Agent tests. One fixture test compares the database bytes before and after.
2. **Profile list and dialog — implemented.** Local profiles show the action;
   team profiles show it only with both required rights. The dialog has
   loading/empty/error/retry/history states, per-origin confirmation, error and
   success feedback, and team-sync guidance. English and all 14 other supported
   interface dictionaries include the labels.
3. **Windows verification — source/build checks passed; application click path
   remains unverified.** Agent and Tauri Windows checks, 309 Agent tests plus
   3 ignored, 58 Tauri tests, 60 desktop tests and production build pass. The
   isolated installed-browser smoke command was rejected by the host command
   runner before execution, so no real-browser data-clearing claim is made.
4. **Per-site cleanup — implemented and protocol payload verified.** The Agent
   validates the origin against recent history, uses the existing CDP client,
   and closes profiles it opened even when the operation fails. A local fake
   CDP test checks the exact origin-scoped storage list and verifies that
   `http_cache` is excluded. Windows tests cover the two team grants and the
   maintenance launcher switches. Team profile operations use the server lock
   and upload lifecycle. Live shipped-browser execution remains part of item
   3's outstanding Windows flow check.

## Remaining acceptance

- Run the full Tauri UI flow against an isolated Windows profile fixture and
  the installed Fury core; verify the site row and title, clear the selected
  origin, and confirm the HTTP cache and history record remain. The host runner
  rejected the first isolated browser-smoke command before it started; owner:
  host command runner; release: permit a safe, verified cleanup of that exact
  task-owned temporary profile, or provide an equivalent approved runner path.

## Verification record

- `cargo test -p fury-agent history::tests -- --nocapture`: 8 passed.
- `cargo test -p fury-agent cookies::tests::site_cleanup_targets_only_the_origin_storage_types -- --nocapture`: 1 passed.
- `cargo test -p fury-agent launcher::tests::maintenance_launch_does_not_restore_the_profile_session -- --nocapture`: 1 passed.
- `cargo test -p fury-desktop profile_data_permission_tests -- --nocapture`: 1 passed.
- `cargo test -p fury-agent -- --quiet`: 309 passed, 3 ignored.
- `cargo test -p fury-desktop -- --quiet`: 58 passed.
- `cargo test -p fury-agent ipc::tests::start_urls_open_on_every_launch_and_the_start_page_once -- --nocapture`: 1 passed.
- `cargo check -p fury-agent`: passed on Windows x64.
- `cargo check -p fury-desktop`: passed on Windows x64.
- `npm test`: 60 passed.
- `npm run build`: passed; lazy `ProfileHistory` chunk emitted.
- `git diff --check`: passed.
- `cargo fmt --all --check`: not clean on the existing workspace; it reports
  formatting differences across untouched files. The new history module is
  rustfmt-formatted, and no whole-workspace formatting rewrite was applied.
