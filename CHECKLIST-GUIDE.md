# Project Carbon — How to complete each task

Companion to `CHECKLIST.md`. Each entry gives **What** (the outcome) and **How** (steps to get there). Tick a task in `CHECKLIST.md` only when its Done-when criteria pass.

**New to Rust? Read `BEGINNER-GUIDE.md` first.** It explains the tools, the commands, and walks through the first tasks step by step.

Done so far (verified 2026-12-07): **HK.1** (baseline commits exist, tree clean) and **HK.3** (crate named `carbon`).

---

## Phase 0 — Research and feasibility

**HK.2 Fix stale references**
- What: docs and code stop pointing at `views/config.html`.
- How: `grep -rn "views/config.html" README.md frontend/` then change to `config-top.html`, `config-left.html`, `config-right.html`. Done when the grep returns nothing.

**HK.4 Rename the search-engine field**
- What: `Workspace.engine` / `engine_name` become `search_engine` / `search_engine_name`, so "engine" means only the browser engine.
- How: in `frontend/index.rs` rename the fields, update every `{engine…}` reference in `frontend/views/*.html` and `refresh()`, run `weftc build`, then `grep -rn "engine" frontend/` and check each hit.

**HK.5 Reconcile the setup wizard with the spec**
- What: decide which of the 12 setup steps stay (layout, search engine, theme, mode) and move the rest to Post.
- How: write the decision in `CHECKLIST.md` §8, then remove the extra steps from `frontend/views/setup.html` and the `setup_current` order in `index.rs`. Rebuild and walk the wizard end to end.

**HK.6 Make the weft path portable**
- What: `Cargo.toml` builds from a clean checkout on another machine.
- How: either vendor weft into the repo or reference it by a git URL with a pinned rev (`weft = { git = "…", rev = "…" }`). Clone the repo into a new empty directory elsewhere on disk, run `cargo build`, and confirm it succeeds.

**P0.1 Record what weft and Blitz can and cannot do**
- What: every claim in `CHECKLIST.md` §1 backed by a test.
- How: make a small weft page per claim (JS absent, no `<select>`, no placeholder, key handling), run it, and record pass/fail in a table in `docs/capabilities.md`.

**P0.2 GATE — Engine spike**
- What: a real site renders in a native window beside the weft chrome.
- How: try candidates in order of cost: (1) CEF via the `cef` Rust bindings, (2) WebKitGTK via `webkit2gtk` in a GTK window, (3) Servo embedding. Start with WebKitGTK: `pacman -S webkit2gtk-4.1`, write a 30-line program that opens a GTK window with a WebView and loads a complex site. Put the chrome in a strip above it. Record time to build, binary size, and any crash. Write the result to `docs/spike-engine.md`.

**P0.3 Confirm Blitz cannot be the page renderer**
- What: a written, dated failure of a real site in Blitz.
- How: load a complex site's saved HTML through weft/Blitz, screenshot the result next to the real site, and note what breaks (scripts, fonts, layout). Save both screenshots under `docs/`.

**P0.4 / P0.5 / P0.6 / P0.7 Survey engines (Chromium, Gecko, WebKit, Servo)**
- What: a comparison: embedding API, binary size, update cadence, Linux packaging, licence.
- How: for each, read the official embedding docs and the release notes for the last 12 months. Fill one row per criterion in `docs/engine-survey.md` and cite the URL for each cell. Mark anything you could not verify "unverified".

**P0.8 GATE — Licence review**
- What: a licence table with obligations for each candidate.
- How: for each engine, record the licence (e.g. WebKitGTK LGPL, Chromium BSD-style, Gecko MPL), notice requirements, trademark rules for the name, and whether DRM/codecs need separate licences. Anything unclear goes to a lawyer before you ship.

**P0.9 Cross-platform support matrix**
- What: a grid of engine × OS (Linux, Windows, macOS) with status and source.
- How: fill from each engine's platform page. Leave unknown cells as "unverified" with a link to what you checked.

**P0.10 Survey mod and extension architectures**
- What: how Firefox WebExtensions, Chromium extensions, Zen-style chrome mods and qutebrowser userscripts modify the UI and what permissions they get.
- How: read each project's extension docs; for each, note: which UI parts can change, which APIs exist, and how permissions are granted. Put it in `docs/mod-survey.md`.

**P0.11 Technical limitations register**
- What: one list of every limit found, with severity and mitigation.
- How: collect from P0.1–P0.10 into `docs/limitations.md` with columns: ID, limit, source, severity, mitigation or "accepted".

**P0.12 GATE — First OS**
- What: a written decision.
- How: write the recommendation (Linux, Arch first) and the reasons in `docs/decisions/0001-first-os.md`. Get your explicit approval, then record it in the checklist change log.

**P0.13 Initial release scope**
- What: a one-page scope with a "not in MVP" list.
- How: copy `CHECKLIST.md` §3 into `docs/scope.md`, remove anything you disagree with, and confirm every MVP task ID is present.

**P0.14 GATE — Choose MVP browser engine**
- What: a decision record.
- How: a table of the candidates with scores on: embedding API, fork cost, licence, Linux fit, web compatibility from P0.3. Pick one and write why, in `docs/decisions/0002-engine.md`.

**P0.15 GATE — Choose UI host**
- What: which process draws the chrome and which draws the page.
- How: draw the two processes and the window layout in `docs/decisions/0003-ui-host.md`. Decide after P0.2 result is known.

---

## Phase 1 — Product architecture

**P1.1 Architecture overview**
- What: one document with every component and its interfaces.
- How: create `docs/architecture.md`. Draw boxes for Core, UI, Modules, Config, Bonds, Sync, Installer; label each with its process and the protocol between them.

**P1.2 Carbon Core responsibilities**
- What: a table assigning each browser feature to exactly one owner.
- How: list every feature from P3 and P6, put one owner per row in `docs/architecture.md`.

**P1.3 UI architecture**
- What: how screens, views and components compose.
- How: document the `index.html` → `w-view` → `views/*.html` → components flow, and the limits from P0.1 in `docs/ui-architecture.md`.

**P1.4 Shared layout state model**
- What: one tab and workspace schema that both layouts read.
- How: start from `Tab` and `Workspace` in `frontend/index.rs`. Write `docs/state-model.md` with each field, its type, who writes it, and which layout reads it. Remove fields that only exist for the mockup.

**P1.5 Two native layouts**
- What: a spec for vertical and horizontal layouts over the same state.
- How: list each region (sidebar, strip, toolbar, address bar, page area) and what it shows, in `docs/layouts.md`.

**P1.6 Component system**
- What: replaceable slots with contracts.
- How: for each slot (tab system, address bar, toolbar, sidebar, workspace manager, side panel, dashboard) write its inputs, outputs and events in `docs/components.md`.

**P1.7 GATE — Mod runtime model**
- What: a decision among rebuild-based, runtime script, WASM, or hybrid.
- How: write the options with their limits from R3 in `docs/decisions/0004-mod-runtime.md`. Test one option with a 20-line mod that changes a label without rebuilding Core.

**P1.8 Core ↔ UI protocol**
- What: commands, events and a message schema.
- How: list every click in the browser screen as a command and every state change as an event. Define them as JSON schemas in `docs/protocol.md`.

**P1.9 Configuration storage design**
- What: file format, location, schema, version.
- How: pick TOML or JSON, write a sample file and a JSON Schema for it, and check the sample against the schema with a validator.

**P1.10 Profile data storage design**
- What: where history, bookmarks, sessions and downloads live.
- How: one folder per profile (`~/.local/share/carbon/profiles/<name>/`), one file or table per data type, documented in `docs/storage.md`.

**P1.11 Mod API definition**
- What: the surface mods can call, with versions.
- How: list each function a mod may call with its permission, in `docs/mod-api.md`, and add a `api_version` field.

**P1.12 Security boundaries**
- What: which code runs with which privileges.
- How: a table: engine content, Core, UI, mods, and for each what it may read and call. Add a diagram.

**P1.13 Compatibility requirements**
- What: supported engine, OS and API versions and how long each is supported.
- How: write `docs/compatibility.md` with a support window per version and a rule for refusing incompatible mods.

**P1.14 Layout switching rules**
- What: which state survives a layout switch.
- How: table with one row per state item: preserved or reset, and why.

**P2.1 – P2.12 Technology stack entries**
- What: one recorded choice per area (engine, UI framework, language per component, process model, storage, networking, mod runtime, config library, installer, build, testing, packaging), each with trade-offs.
- How: for each area create a short entry in `docs/stack.md`: options, chosen, two reasons, one trade-off. Link to the decision record from P0.14/P0.15/P1.7 where one exists. For P2.5 storage, benchmark SQLite with 100k history rows before choosing. For P2.12 packaging, write a PKGBUILD and build it in a clean chroot (`extra-x86_64-build` from `devtools`).

---

## Phase 3 — Browser foundation (needs the engine decision)

**P3.1 Launch the engine in a window**
- What: Carbon opens an engine-backed window and closes cleanly.
- How: follow the engine's "hello world" in the spike from P0.2, inside the Carbon crate. Run launch/quit in a loop of 20 and check for crashes with `journalctl` or the exit code.

**P3.2 Render a real website (M1)**
- What: a real site visible in Carbon.
- How: load a site you pick (e.g. a documentation site), take a screenshot (`grim` on Wayland or `import` on X11), and save it under `docs/screenshots/m1.png`.

**P3.3 URL navigation**
- What: typed URLs load.
- How: normalise input (add `https://` if no scheme), call the engine's load method, and show an error page for failures. Test `https://example.com`, `http://localhost:8000`, and `not a url`.

**P3.4 Address bar**
- What: field that holds and submits the URL.
- How: a text input bound to the current URL, submitting on Enter. Keep the field in sync with navigation. Note the weft limits (no placeholder, IME untested) in the test notes.

**P3.5 Back and forward / P3.6 Reload and stop**
- What: buttons that call the engine's history and load controls.
- How: wire each button to the engine's `go_back`, `go_forward`, `reload`, `stop_loading` method. Test 10 navigations and compare with the page's own history.

**P3.7 Tab create and close**
- What: new and close tab actions.
- How: `Core::create_tab()` and `Core::close_tab(id)`. Write the rule for closing the last tab (e.g. open the new-tab page) in `docs/behaviour.md`.

**P3.8 Multiple tabs with independent state**
- What: each tab keeps its page and history.
- How: one engine view per tab; switching shows one and hides the others. Test 10 tabs, each with a different URL, then switch between them and check each keeps its place.

**P3.9 Browser profiles**
- What: separate data per profile.
- How: pass a different data directory to the engine for each profile. Create two profiles, log into a test site in one, and confirm the other is logged out.

**P3.10 History / P3.11 Bookmarks**
- What: saved, listable records that survive restart.
- How: a SQLite table for history (url, title, time) and bookmarks (url, title, folder). Write on navigation completion. Test by restarting and listing.

**P3.12 Downloads**
- What: a file saves to a chosen folder.
- How: use the engine's download event and save to `~/Downloads` by default. Weft has no file dialog, so the path is set in config. Test a 100 MB file and compare `sha256sum`.

**P3.13 Persistent sessions / P3.14 Crash-safe session save**
- What: tabs restored after restart; survive `kill -9`.
- How: write the tab list (url, workspace, pinned) to a JSON file on every change, via a temp file and rename so a crash can't corrupt it. Test: open 5 tabs, `kill -9`, relaunch, check the tabs return.

---

## Phase 4 — Native UI

For each layout task, the How is the same pattern: bind the control to the shared state from P1.4, make the action a Core command from P1.8, then test it in both layouts.

**P4A.1 Sidebar shell**: bind the sidebar `w-for` to the tab list in state. Test: create a tab in Core, see it appear within one redraw.
**P4A.2 Vertical tabs**: list tabs from state with title and favicon letter. Test: 200 tabs scroll smoothly.
**P4A.3 Collapsible sidebar**: toggle a `sidebar_open` field and persist it. Test: restart keeps the state.
**P4A.4 Resizable sidebar**: weft has no drag events (R4), so either keep the width cycle button as the MVP behaviour and record it, or add a drag handle once weft supports pointer events. Clamp to min and max.
**P4A.5 Workspaces in sidebar**: filter tabs by `ws` field; switch sets the current workspace. Test: switching doesn't change other workspaces.
**P4A.6 Pinned tabs / P4B.4**: set `pinned`, move to the pinned grid, persist. Test: restart keeps pins.
**P4A.7 / P4B.5 Tab groups**: group by the `group` field, with a collapse toggle. Test: a group survives restart.
**P4A.8 / P4B.2 Navigation toolbar**: wire back, forward, reload to Core commands from P3.5–P3.6.
**P4A.9 / P4B.3 Address bar in layout**: reuse the component from P4C.3, do not copy it.
**P4A.10 / P4B.8 Context menus**: weft gives no mouse position (R4), so use a menu button per tab that opens a menu. Test each menu item.
**P4B.1 Horizontal tab strip**: bind the strip to the tab list; overflow scrolls horizontally. Test with 30 tabs.
**P4B.6 Workspaces (horizontal)**: same as P4A.5 with the workspace switcher in the toolbar.
**P4B.7 Bookmarks toolbar**: list bookmarks from P3.11 as buttons. Test one click opens one.
**P4C.1 Switch layout**: a `layout` field plus a command; test 50 switches in a loop and assert tabs and active tab are unchanged.
**P4C.2 Preserve state**: apply the table from P1.14 and test each row.
**P4C.3 Shared components**: move address bar and menus into one component file used by both layouts; check with grep that no duplicates remain.
**P4C.4 Responsive**: write the breakpoints (e.g. below 900 px the sidebar collapses). Test at 800, 1200 and 1920 px.
**P4C.5 Layout presets**: store `layout` in the config key from P1.9; installer and Config both read it.

---

## Phase 5 — Search and navigation

**P5.1 Default search engine**: a `default_engine` field; non-URL input builds the query URL with `%s` replaced by the URL-encoded text. Test: "cats" goes to the default engine.
**P5.2 Search engine manager**: list, enable, disable, reorder; save to config. Test: restart keeps order.
**P5.3 Custom engine**: validate the template contains `%s` and is `https://`. Test a template with and without `%s`.
**P5.4 `!bangs`**: parse a leading `!shortcut ` and route once. Reject duplicate shortcuts. Test each built-in shortcut.
**P5.5 Suggestions (Post)**: pick one engine's suggest endpoint, check its terms, add a privacy switch that turns it off. Test: off means no requests.
**P5.6 URL detection**: rule: has a scheme, or a dot without spaces, or `localhost`, or an IP. Make a 50-input test file (`tests/url_detect.txt`) with expected results and run it.
**P5.7 Autocomplete (Post)**: match typed prefix against history and bookmarks; complete inline. Test: typing `gith` completes a visited GitHub URL.
**P5.8 Search history (Post)**: add a table; off switch writes nothing. Test: with off, the table stays empty.
**P5.9 Per-workspace engine**: `search_engine` on the workspace overrides `default_engine` (after HK.4). Test two workspaces with two engines.

---

## Phase 6 — Core features

**P6.1 Session restoration**: covered by P3.13–P3.14; test it again here after P6.2–P6.4 are in.
**P6.2 Privacy controls**: a "Clear data" action that deletes history, cookies and sessions for the profile. Test: after clear, the profile folder has no history rows.
**P6.3 Cookie management**: list cookies per site and delete one. Test: delete a site's cookies, reload, check logged out.
**P6.4 Permissions**: a per-site table (camera, mic, location, notifications) with allow/deny, passed to the engine's permission request. Test: deny camera, a test page's request is refused.
**P6.5 PDF viewer**: open a `.pdf` URL in a tab. Check whether the engine renders it; if not, hand off to an external viewer. Record which.
**P6.6 Developer tools**: add a menu item that opens the engine's inspector for the current page. Test: inspector opens.
**P6.7 Password manager (Post)**: needs P10.4 first. Store credentials encrypted with a key from the OS keyring (`secret-service` via the `keyring` crate). Test: a stored password isn't readable from the profile files.
**P6.8 Extension manager (Post)**: decide extension format from P0.10, install one, enable and disable it. Test each step.
**P6.9 Ad and tracker blocking (Post)**: use the engine's content-blocking hook with a filter list. Test: a test tracker is blocked and the counter increases.
**P6.10 Reader mode (Post)**: extract article text (readability-style) and show it in a reader view. Test on one article.
**P6.11 Split view (Post)**: two engine views side by side with a divider. Needs P4C.1. Test resize.
**P6.12 Picture-in-picture (Future)**: check the engine supports it first (P0.14); if not, record "not supported".
**P6.13 Translation (Future)**: needs a privacy review and an engine or service that allows it. Record the decision before any build.

---

## Phase 7 — Carbon Modules (after P1.7)

**P7.1 Module architecture**: one diagram showing how a module plugs into each slot from P1.6. Write `docs/modules.md`.
**P7.2 Manifest format**: write `carbon-module.toml` (name, version, api_version, slots, permissions, dependencies), a JSON Schema, and a validator. Test one valid and one invalid file.
**P7.3 Replacement interfaces**: for each slot, the trait or function signature a module implements. Write it in `docs/mod-api.md` and check a sample module compiles against it.
**P7.4 Lifecycle**: a state machine (installed, enabled, loaded, disabled, failed, removed). Test every transition in a unit test.
**P7.5 Dependencies (Post)**: resolve by name and version; refuse missing ones. Test a missing dependency.
**P7.6 Compatibility check**: refuse a module whose `api_version` doesn't match. Test one mismatch.
**P7.7 Permissions**: the module declares permissions; the user approves at install; calls without approval fail. Test a call outside its permission.
**P7.8 Install from a local file**: copy the module into the modules folder after manifest and permission checks. Test one module installs and appears in the list.
**P7.9 Removal**: delete the module folder and its data after confirmation. Test: no files left.
**P7.10 Updates (Post)**: install the new version beside the old, switch, keep the old for rollback. Test a version bump.
**P7.11 Module configuration**: the module's settings live in its own config section; show them in Config. Test a setting changes behaviour.
**P7.12 Isolation**: run module code so a panic is caught (e.g. `catch_unwind` in-process, or a separate process). Test: a panicking test module leaves Core running.
**P7.13 Recovery**: count crashes per module; after three, disable it and show a notice. Test three crashes.

---

## Phase 8 — Bonds and Lab (Post)

**P8.1 Architecture**: draw install and update flows in `docs/bonds.md`.
**P8.2 Repository format**: an `index.json` listing modules with version, url, sha256, api_version. Test a local index with two entries.
**P8.3 Search**: filter the index by name and tag. Test 1,000 generated entries under 100 ms.
**P8.4 Categories**: one category field per module; browse by it.
**P8.5 Previews**: store a screenshot URL in the index and show it. Test one loads.
**P8.6 Install from repo**: download, check sha256, then run the P7.8 install. Test one module.
**P8.7 Updates from repo**: compare installed and index versions; offer the update. Test an older module.
**P8.8 Dependency resolution**: follow the dependency list from P7.5 through the index. Test a chain of three.
**P8.9 Compatibility indicator**: compare `api_version` with the Core's; show a badge. Test an incompatible module.
**P8.10 Permission summary**: map each permission to a plain sentence shown before install. Test one module's summary.
**P8.11 Repositories**: a list in config, official first. Test adding and removing a second repo.
**P8.12 Signing**: sign `index.json` and each module with a key (e.g. `minisign`); verify before install. Test a tampered file is refused.

---

## Phase 9 — Carbon Config (MVP subset first)

**P9.1 Studio design**: a spec in `docs/config-studio.md` naming each setting and its owner module.
**P9.2 Appearance settings**: theme (light, dark, system) and accent saved to config and applied on start. Test: restart keeps the theme.
**P9.3 Component hierarchy**: a tree that mirrors the slots in P1.6, shown in Config. Test: tree matches the slots.
**P9.4 Replace from Config**: a dropdown per slot listing modules that implement it. Test: choosing one changes the slot.
**P9.5 Enable/disable**: a switch per module that calls P7.4. Test: a disabled component disappears and returns.
**P9.6 Layout customization**: sidebar side, default width, tab placement as settings. Test: change applies without restart.
**P9.7 Live preview**: render the browser preview from the same state as the live browser. Test a setting appears in the preview within one redraw.
**P9.8 Import/export**: write and read the config file. Test: export then import gives identical settings.
**P9.9 Restore defaults**: a reset per setting and a reset-all. Test: reset returns defaults.
**P9.10 Validation**: run the P1.9 schema check on each save and show the error. Test each invalid example is rejected.

---

## Phase 10 — Privacy, security, networking

**P10.1 DNS**: a setting that passes the chosen resolver to the networking layer (P2.6). Test: one request uses it (check with `tcpdump` or a DNS test site).
**P10.2 Privacy defaults**: a table of defaults (history on, suggestions off, telemetry off) in `docs/privacy.md`. Test each default in a fresh profile.
**P10.3 Site permissions store**: save per-site decisions (from P6.4) and enforce them. Test: a denied permission is not granted.
**P10.4 Credential storage**: use the OS keyring (`secret-service`), never plain files. Test: the profile folder has no readable passwords.
**P10.5 Tracking protection**: load a block list, update it on a schedule with a signature check. Test: a test tracker is blocked.
**P10.6 Mod permission enforcement**: every mod API call checks the permission list first. Test a test mod calling an undeclared function gets refused.
**P10.7 Mod sandboxing**: run mods with no filesystem access beyond their folder (e.g. a separate process with restricted paths, or a WASM sandbox). Test: a test mod can't read `~/.ssh`.
**P10.8 Update verification**: check the signature on each Carbon update before install. Test a tampered update is refused.
**P10.9 Security audit**: give the source, the threat model (P10.10) and the protocol doc to a reviewer. Fix criticals before M9.
**P10.10 Threat model**: a table of assets, attackers, mitigations in `docs/threat-model.md`. Use STRIDE per boundary from P1.12.

---

## Phase 11 — Installer

**P11.1 Welcome screen**: first-run check: if no config exists, show the wizard. Test: second run skips it.
**P11.2 Layout choice**: write `layout` to config. Test: browser opens in the chosen layout.
**P11.3 Search engine choice**: list the built-in engines and custom; write `default_engine`. Test: first query uses it.
**P11.4 Theme choice**: write `theme`; "system" reads the OS dark setting. Test both.
**P11.5 Installation mode**: define what Simple, Advanced, Tinkerer and NERD each change in `docs/install-modes.md`. Test each mode writes the expected config.
**P11.6 Install components**: install the built binary and data folders to the paths from P14.3. Test on a clean Arch VM.
**P11.7 Initial config**: write the answers as a config file and validate it (P9.10).
**P11.8 Launch**: start Carbon at the end of the wizard. Test: the browser opens after install.

---

## Phase 12 — Carbon Sync (Future)

Do not start until M9. For each task, first write the design in `docs/sync.md`:
- **P12.1 Architecture**: choose client-server or peer-to-peer and state the trust model.
- **P12.2 Bookmarks / P12.3 Settings / P12.4 Workspaces / P12.5 Modules**: define the record format, sync via the chosen architecture, and test two clients match.
- **P12.6 Conflicts**: last-writer-wins per item with a conflict copy; test two edits.
- **P12.7 Secure data**: encrypt on the client with a key the server never sees; test the server cannot read a bookmark.

---

## Phase 13 — Testing and optimisation

**P13.1 Unit tests**: `cargo test` covering config, URL detection, templates, state model. Add to CI (P2.10).
**P13.2 Integration tests**: start Core with the engine, open tabs, navigate, restart, check session. Run in CI under `xvfb-run` if headless.
**P13.3 UI tests**: scripted layout switch and address bar test. Use the engine's automation or a screenshot diff.
**P13.4 Compatibility**: a fixed list of 20 sites in `tests/sites.txt`; a script loads each and records pass/fail.
**P13.5 Mod compatibility**: a test mod built against each supported `api_version`; load it on each.
**P13.6 Security tests**: permission-refusal and sandbox tests from P10.6–P10.7 in CI.
**P13.7 Memory profiling**: open 10 tabs, read RSS with `ps -o rss`, record. Repeat with `heaptrack` if needed.
**P13.8 CPU profiling**: `perf record` during navigation, save the report.
**P13.9 Startup benchmark**: time from launch to first frame over 10 runs; record median.
**P13.10 Tab performance**: open 100 tabs, time switching; record.
**P13.11 Crash recovery**: P3.14 test in CI (kill, relaunch, check tabs).
**P13.12 Long run**: launch with 20 tabs and a script that navigates; check RSS after 72 hours.

---

## Phase 14 — Packaging and distribution

**P14.1 Release build**: `cargo build --release` with `Cargo.lock` committed; build twice and compare `sha256sum`.
**P14.2 Generic Linux package**: build an AppImage or tarball; install on one other distro.
**P14.3 Arch package**: write a `PKGBUILD`; build in a clean chroot with `extra-x86_64-build`; install with `pacman -U`.
**P14.4 Install and removal**: `pacman -R` and check no files remain under `/usr` or the config dirs you expect to clear.
**P14.5 Updates**: build version `0.1.1`, install over `0.1.0`, check it runs.
**P14.6 Rollbacks (Post)**: keep the previous package; `pacman -U` the old version back; test.
**P14.7 Channels and signing**: sign the package with `gpg` or `minisign`; the installer refuses unsigned. Test one unsigned file.
**P14.8 Documentation**: an install page, a usage page and a mod API page; have someone who didn't write them install from them.
**P14.9 First public release (M10)**: all MVP tasks done and M9 reached; tag the release and publish.

---

## Phase 15 — Post-MVP and future

Not scheduled. Before any of these starts, write a one-page feasibility note in `docs/ideas/` answering: which engine feature it needs, the security risk, and the maintenance cost. Then move it into a phase.
