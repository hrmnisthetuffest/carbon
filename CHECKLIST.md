1# Project Carbon — Master Development Checklist

> **ONE FOUNDATION. INFINITE CONFIGURATIONS.**
> This file is the single source of truth for Carbon's development. Update it, don't keep a second list.

Last reviewed: 2026-12-06 · Baseline: no task is marked complete. Work that exists only as a visual mockup is recorded in [§1 Existing assets](#1-existing-assets-visual-prototype-not-complete), not checked off.

---

## How to use this file

**Legend**

- `- [ ]` not started · `- [x]` completed (only when the Done-when criteria are verified)
- **Priority:** Critical · High · Medium · Low
- **Scope:** MVP (needed for first usable release) · Post (important, after MVP) · Future (long-term idea)

**Task format.** Each task has two lines: the name and explanation, then a metadata line:

```
- [ ] **X.1 Task name** — what it is and why it matters.
  Result: … · Deps: P3.1, P0.14 · Priority: Critical · Scope: MVP · Done when: …
```

**Rules**

1. Tasks are referenced by ID only. Dependencies cite IDs.
2. Nothing is ticked because it was discussed or designed. Ticking requires the Done-when criteria to be met and verified.
3. When a task is completed: tick it, recalculate §0, and list which tasks it unblocks.
4. When architecture changes: update or remove affected tasks, add new ones, and record the change in §9.
5. Gate tasks (marked **GATE**) block everything downstream of them. Do not start dependents until the gate is decided.

---

## 0. Project dashboard

| Metric | Value |
|---|---|
| Overall progress | `░░░░░░░░░░░░░░░░░░░░` **0 / 196 tasks (0%)** |
| MVP progress | `░░░░░░░░░░░░░░░░░░░░` **0 / 140 MVP tasks (0%)** |
| Current phase | **Phase 0: Research and Feasibility** |
| Completed tasks | 0 |
| Remaining tasks | 196 |
| Milestones reached | None (M0 not reached) |

*Counts come from this file: 183 checklist tasks in §2 plus 13 feature rows in the Phase 6 table = 196. MVP: 134 checklist tasks plus 6 Phase 6 rows = 140. Recount when tasks are added or removed.*

**Critical blockers**

1. **GATE P0.14 — browser engine not chosen.** Blocks M1 and everything in Phases 3–5. The current prototype's "browser" is a mockup; weft/Blitz renders HTML/CSS but has no JavaScript, no WebView and is not a browser engine (see R1).
2. **GATE P1.7 — mod runtime model not decided.** The current `weftc build` step produces compile-time Rust, which conflicts with runtime-replaceable modules (see R3). Blocks Phases 7–9.
3. **P0.15 — UI host not decided** (keep weft/Blitz for chrome, or another toolkit).

**Next five recommended actions**

1. **HK.1** Create a baseline git commit of the prototype (after your approval).
2. **P0.2** Spike: host a real engine's web view in a native window next to the weft chrome.
3. **P0.12** Decide the first supported OS (recommendation: Linux, Arch-first).
4. **P0.8** Licensing and distribution review for the engine candidates.
5. **P1.4** Define the shared layout state model from the existing `Tab` and `Workspace` data.

---

## 1. Existing assets (visual prototype, not complete)

These are **visual prototypes with sample data**. None of them is a functional browser. They are recorded here for reference and are not checked off anywhere in the checklist.

| Area | What exists | Status |
|---|---|---|
| Weft prototype (`frontend/`) | Browser screen with vertical sidebar and horizontal tab strip, layout switch, sidebar collapse and width cycling, workspaces, pinned tabs, tree-tab and terminal-nav "mods", reader mode, PiP, split view, bookmarks, history, downloads and extensions panels, menu and palette | **Visual prototype.** Tabs, pages, history and downloads are hard-coded sample data. No engine. |
| Search engines screen | Seven built-in engines (Google, DuckDuckGo, Bing, Brave, Ecosia, Startpage, Kagi) with `!bang` shortcuts, add-engine form, default engine, per-workspace engine field (`Workspace.engine`) | **Visual prototype.** Not wired to a real search or URL. |
| Carbon Config screen | Layout, theme and accent controls, with live preview split across `config-top`, `config-left` and `config-right` | **Visual prototype.** Changes do not persist. |
| Carbon Bonds screen | Make-believe module store | **Visual prototype.** Nothing is downloaded or installed. |
| Setup wizard (`views/setup.html`) | 12 steps: welcome, mode, layout, engine, components, look, privacy, network, mods, review, install, done | **Visual prototype.** Step count is higher than the spec's minimal installer (see HK.5). |
| Design mockups (`claude_design_files/carbon-design.zip`) | Screens named V1–V9 (vertical variants), H1–H5 (horizontal), S1–S3 (address bar and palette), R1–R3 (tree tabs, terminal nav, dashboard), plus Config, Bonds, Setup, Search and Tokens | **Design only.** Not implemented. |

**Known prototype conflicts to resolve** (tracked as HK tasks): `README.md` and `index.rs` refer to `views/config.html`, which does not exist (split into `config-top/left/right`). `Cargo.toml` names the package `oxide`, not `carbon`. Paths to the weft checkout are absolute (`/home/hrmn/Projects/html_to_rust`).

**Engine facts checked against source (2026-12-06):**

- weft's own README says: "There is no WebView, no browser and no JavaScript."
- Blitz (the layout and paint engine underneath weft) is licensed MIT OR Apache-2.0 and is described as **beta**. Its parity test against headless Chrome passes 931 of 988 CSS cases and 904 of 1,000 HTML cases, so it is not a web-compatibility engine.
- weft limitations that affect Carbon: no built-in async (a handler that waits freezes the window), no persistence helpers, no file dialogs or app menus, no routing (screens cannot be tied to URLs), no event object (no modifier keys or mouse position), no `<select>`, no placeholder text, IME **untested**, and views cannot be replaced at runtime.
- weft is tested on Linux Wayland only. X11, macOS and Windows are supported by the engine but untested.

---

## 2. Master checklist

### PHASE 0 — Research and Feasibility

*Goal: decide what Carbon is built on, and prove it with spikes before committing.*

#### Housekeeping (prototype hygiene)

- [x] **HK.1 Create a baseline git commit** — the repo has no commits; everything is untracked. Commit the prototype as the starting point so later changes are reviewable.
  Result: one clean commit of the current prototype · Deps: none · Priority: High · Scope: MVP · Done when: `git log` shows the baseline and `git status` is clean for the tracked files.

- [ ] **HK.2 Fix stale references** — `README.md` and `frontend/index.rs` (section 8 header) refer to `views/config.html`, which does not exist.
  Result: docs match files · Deps: none · Priority: Low · Scope: MVP · Done when: grep for `views/config.html` returns nothing.
  > **Beginner how-to:** Run `grep -rn "views/config.html" README.md frontend/`. Replace each hit with `config-top.html`, `config-left.html` or `config-right.html`. Run `weftc build && cargo check`, then `git commit -am "HK.2 fix stale refs"`.

- [x] **HK.3 Decide the package name** — `Cargo.toml` says `oxide`, the product is `carbon`.
  Result: one name used in the crate, binary and window title · Deps: none · Priority: Low · Scope: MVP · Done when: name is decided and applied.

- [x] **HK.4 Rename the search-engine field** — `Workspace.engine` and `engine_name` mean *search* engine, which can be confused with the browser engine. The spec requires the two to stay separate.
  Result: `search_engine` naming used everywhere · Deps: none · Priority: Medium · Scope: MVP · Done when: grep finds no ambiguous `engine` field on search-related structs.
  > **Beginner how-to:** Open `frontend/index.rs`, find `pub struct Workspace`, rename `engine` to `search_engine` and `engine_name` to `search_engine_name`. Use your editor's Rename feature, then `weftc build` and fix any error it names.

- [ ] **HK.5 Reconcile the setup wizard with the spec** — the prototype asks about browser engine, components, privacy, network and mods. The spec's installer has four choices: layout, search engine, theme, mode.
  Result: wizard matches the spec, or the extra steps are moved to Post · Deps: P11.1 · Priority: Medium · Scope: MVP · Done when: a decision is recorded and the wizard matches it.
  > **Beginner how-to:** Step 1: write the kept steps (layout, search engine, theme, mode) in §8. Step 2: in `frontend/views/setup.html` delete the `<div w-if="setup_current == '...'">` blocks for the other steps, and remove their names from `index.rs`. Then `weftc build` and `cargo run` and click through.

- [ ] **HK.6 Make the weft path portable** — `Cargo.toml` uses absolute paths to `/home/hrmn/Projects/html_to_rust`, so the build cannot be reproduced elsewhere.
  Result: a documented, reproducible dependency on weft · Deps: P2.2 · Priority: High · Scope: MVP · Done when: a clean checkout builds on a second machine following the README.
  > **Beginner how-to:** Clone the repo into a new empty folder elsewhere, then run `cargo build` there. If it fails on a path, replace the absolute path in `Cargo.toml` with a git URL and a pinned `rev`.

#### Research and feasibility

- [ ] **P0.1 Record what weft and Blitz can and cannot do** — partly done: findings are in §1. Verify each claim with a test before relying on it.
  Result: a capability table with evidence · Deps: none · Priority: Critical · Scope: MVP · Done when: each claim in §1 has a passing or failing test, or is marked unverified.
  > **Beginner how-to:** Create `docs/capabilities.md` as a table: Claim | Test | PASS/FAIL. For each claim in §1, write a tiny page in `frontend/views/test.html`, run `cargo run`, record the result, then delete the test file.

- [ ] **P0.2 GATE — Spike: host a real engine's web view in a native window next to the weft chrome** — the central question. Candidates: CEF (Chromium), WebKitGTK, Servo. Do not build on any of them until this is answered.
  Result: a window with weft chrome on top and a live web page below, or a documented reason it cannot be done · Deps: P0.1 · Priority: Critical · Scope: MVP · Done when: a real site (not a sample page) renders in the window, with the chrome and the page in the same process or the same window, and the result is written up.
  > **Beginner how-to:** Follow the Part 5 walkthrough in `BEGINNER-GUIDE.md`: `sudo pacman -S webkit2gtk-4.1 gtk3`, then build a separate `engine-spike` project with a window and a web view. Test a complex site and write the result in `docs/spike-engine.md`.

- [ ] **P0.3 Confirm Blitz cannot be the page renderer** — test a non-trivial site in Blitz to confirm it fails. This closes the question so nobody revisits it.
  Result: a short written result · Deps: P0.1 · Priority: High · Scope: MVP · Done when: the result is recorded with the site, the failure and the date.
  > **Beginner how-to:** Save a complex site's HTML and load it in the weft prototype. Take screenshots of the real site and the prototype side by side (`grim` on Wayland, or the screenshot key in your desktop). Save both in `docs/` with the date.

- [ ] **P0.4 Survey Chromium embedding (CEF and Chromium Content)** — assess embedding API stability, binary size, update cadence, Linux packaging, and process model.
  Result: comparison notes · Deps: P0.2 · Priority: High · Scope: MVP · Done when: notes cover each of the five criteria with a source.
  > **Beginner how-to:** Open the CEF and Chromium embedding docs and their last 12 months of release notes. Fill one row per criterion (API, size, updates, Linux packaging, process model) in `docs/engine-survey.md`, with a link for each cell.

- [ ] **P0.5 Survey Gecko embedding (Firefox-based)** — assess whether there is a supported embedding path for desktop, and what a fork would require.
  Result: comparison notes · Deps: P0.2 · Priority: High · Scope: MVP · Done when: notes state the maintenance burden of a fork and whether an embedding API exists.
  > **Beginner how-to:** Read Firefox/Gecko's embedding docs and release notes. Note whether a supported desktop embedding API exists, and what a fork would need. Write it in `docs/engine-survey.md`, marking anything unclear as unverified.

- [ ] **P0.6 Survey WebKit (WebKitGTK and WPE)** — assess the GTK embedding API, Linux integration, and its licence.
  Result: comparison notes · Deps: P0.2 · Priority: High · Scope: MVP · Done when: notes cover API, Linux fit and licence.
  > **Beginner how-to:** Read the WebKitGTK API docs and its licence file. Write its embedding API, Linux fit and licence in `docs/engine-survey.md`.

- [ ] **P0.7 Survey Servo** — assess embedding API maturity and web-compatibility level.
  Result: comparison notes · Deps: P0.2 · Priority: Medium · Scope: MVP · Done when: notes state whether it is viable for a daily-use browser today.
  > **Beginner how-to:** Read Servo's embedding docs and its current status page. Write whether it can run a daily browser today, with a link, in `docs/engine-survey.md`.

- [ ] **P0.8 GATE — Licensing and distribution review** — per candidate: licence, notice and attribution obligations, trademark rules for the engine's name, codec and DRM licensing (e.g. Widevine, if needed), and redistribution terms.
  Result: a licence table and a list of obligations · Deps: P0.4, P0.5, P0.6 · Priority: Critical · Scope: MVP · Done when: each candidate has a verified licence entry, and legal review is requested if any obligation is unclear.
  > **Beginner how-to:** For each candidate, copy the licence name from its repo, list what you must do (notices, attribution) and note any trademark or codec/DRM rule. Anything you cannot read clearly goes to a lawyer before shipping. Save as `docs/licences.md`.

- [ ] **P0.9 Cross-platform support matrix** — what each engine needs on Linux, Windows and macOS, and what the weft chrome needs on each.
  Result: a matrix · Deps: P0.4, P0.5, P0.6 · Priority: Medium · Scope: MVP · Done when: each cell is sourced or marked unverified.
  > **Beginner how-to:** Make a grid in `docs/platform-matrix.md`: rows are engines, columns are Linux, Windows, macOS. Fill each cell from the engine's platform page and link it; write unverified where you cannot confirm.

- [ ] **P0.10 Survey browser mod and extension architectures** — Firefox WebExtensions, Chromium extensions, Zen-style chrome mods, qutebrowser userscripts. Note what each can change and what each cannot.
  Result: notes on modification surfaces · Deps: none · Priority: High · Scope: MVP · Done when: a table compares the four on: what UI they change, what APIs they get, and how they are permissioned.
  > **Beginner how-to:** Read the extension docs for Firefox WebExtensions, Chromium extensions, Zen mods and qutebrowser userscripts. For each, note which UI parts can change and how permissions are granted. Save as `docs/mod-survey.md`.

- [ ] **P0.11 Technical limitations register** — collect every limitation found in the spikes and surveys into one list with severity.
  Result: a living list of limitations · Deps: P0.2–P0.10 · Priority: High · Scope: MVP · Done when: each entry has a severity, a source, and a mitigation or "accepted".
  > **Beginner how-to:** Create `docs/limitations.md` with columns: ID | limit | source | severity | mitigation. Copy every limit from P0.1 to P0.10 into it, one row each.

- [ ] **P0.12 GATE — Decide the first supported OS** — recommendation: Linux (Arch first), because weft is tested there and the target users are Arch-oriented. Windows and macOS follow once the chrome and engine are proven on Linux.
  Result: a recorded decision · Deps: P0.9 · Priority: Critical · Scope: MVP · Done when: the decision is written down with the reasons and the owner's approval.
  > **Beginner how-to:** Write `docs/decisions/0001-first-os.md` with the recommendation (Linux, Arch first) and reasons. Ask the project owner to approve it, then add it to the change log in §9.

- [ ] **P0.13 Define the initial release scope** — write the MVP cut (see §3) as a one-page scope statement, with an explicit "not in MVP" list.
  Result: a scope document · Deps: P0.12, P0.14 · Priority: Critical · Scope: MVP · Done when: the scope is approved and every MVP task ID appears in §3.
  > **Beginner how-to:** Copy §3 of this checklist into `docs/scope.md`. Remove anything you disagree with, and check every MVP ID is still in the file. Get approval, then log it in §9.

- [ ] **P0.14 GATE — Choose the MVP browser engine** — decision record that weighs P0.2–P0.8.
  Result: a decision record with trade-offs · Deps: P0.2, P0.4, P0.5, P0.6, P0.7, P0.8 · Priority: Critical · Scope: MVP · Done when: the engine is chosen, the reasons are written down, and the fork-or-not question is answered.
  > **Beginner how-to:** Create `docs/decisions/0002-engine.md`. Make a table of candidates scored on API, fork cost, licence, Linux fit and the P0.3 result. Pick one and write why in two sentences.

- [ ] **P0.15 GATE — Choose the UI host** — keep weft and Blitz for the chrome (with the page rendered by the engine in P0.14), or move the chrome to another toolkit. Decide the chrome and page split before Phase 1.
  Result: a decision record · Deps: P0.2, P0.14 · Priority: Critical · Scope: MVP · Done when: the decision names what runs in which process and window.
  > **Beginner how-to:** Draw the two processes (chrome, page) and the window layout in `docs/decisions/0003-ui-host.md`. Decide only after P0.2 has a result.

### PHASE 1 — Product Architecture

*Goal: define the parts and their boundaries before writing feature code.*

- [ ] **P1.1 Architecture overview** — write the component map: Carbon Core, UI, Modules, Config, Bonds/Lab, Sync, with the boundaries between them.
  Result: one architecture document · Deps: P0.14, P0.15 · Priority: Critical · Scope: MVP · Done when: every product component from the spec appears with an owner process and an interface.
  > **Beginner how-to:** Create `docs/architecture.md`. Draw one box per component (Core, UI, Modules, Config, Bonds, Sync, Installer), write its process, and draw arrows labelled with the protocol between them.

- [ ] **P1.2 Carbon Core responsibilities** — what Core owns: tabs, navigation, profiles, storage, sessions, engine control. Mark what is not Core.
  Result: a responsibilities table · Deps: P1.1 · Priority: Critical · Scope: MVP · Done when: each browser feature from Phases 3 and 6 is assigned to exactly one owner.
  > **Beginner how-to:** In `docs/architecture.md`, make a table of every browser feature from Phases 3 and 6. Put exactly one owner (Core, UI or Module) in each row.

- [ ] **P1.3 UI architecture** — shell, views, components, and how they are composed (from the current `index.html` and `w-view` model).
  Result: a UI architecture note · Deps: P1.1, P0.15 · Priority: High · Scope: MVP · Done when: a new screen can be added by following the note, and the note names the limits from P0.1.
  > **Beginner how-to:** Write `docs/ui-architecture.md`: describe the flow `index.html` to `w-view` to `views/*.html` to components, and list the weft limits from P0.1 that affect it.

- [ ] **P1.4 Shared layout state model** — define one tab and workspace state model that both the vertical and horizontal layouts read. Start from the existing `Tab` and `Workspace` structs in `frontend/index.rs`.
  Result: a state schema (fields, types, which layout reads which) · Deps: P1.2 · Priority: Critical · Scope: MVP · Done when: both layouts can be rendered from the same state without copying data, and the schema is reviewed.
  > **Beginner how-to:** Open `frontend/index.rs`, find `pub struct Tab` and `pub struct Workspace`. In `docs/state-model.md` write one line per field: name | type | who sets it | which layout reads it. Mark mock-only fields.

- [ ] **P1.5 Two native layouts** — specify the vertical and horizontal layouts as two views over the same state (vertical: collapsible, resizable sidebar; horizontal: tab strip and toolbar).
  Result: a layout spec · Deps: P1.4 · Priority: High · Scope: MVP · Done when: each layout's regions and behaviour are listed, and the shared parts are named.
  > **Beginner how-to:** In `docs/layouts.md`, list each region (sidebar, tab strip, toolbar, address bar, page area) for vertical and horizontal, with what it shows and what it does.

- [ ] **P1.6 Component system** — list the replaceable slots (tab system, address bar, toolbar, sidebar, workspace manager, side panel, dashboard) with a contract for each.
  Result: a slot list with inputs, outputs and events per slot · Deps: P1.3 · Priority: High · Scope: MVP · Done when: each slot has a contract that a mod could implement.
  > **Beginner how-to:** For each slot (tab system, address bar, toolbar, sidebar, workspace manager, side panel, dashboard) write its inputs, outputs and events as a short list in `docs/components.md`.

- [ ] **P1.7 GATE — Decide the mod runtime model** — choose between compile-time (rebuild to change), HTML/CSS plus script at runtime, WASM at runtime, or a hybrid. See R3. This decides whether Carbon Modules can change UI without a rebuild.
  Result: a decision record · Deps: P0.15, P1.6 · Priority: Critical · Scope: MVP · Done when: the model is chosen, its limits are written down, and P7 tasks are reviewed against it.
  > **Beginner how-to:** Write the options (rebuild, runtime script, WASM, hybrid) with their limits in `docs/decisions/0004-mod-runtime.md`. Test one option: make a tiny mod that changes a label without rebuilding Core.

- [ ] **P1.8 Core ↔ UI communication protocol** — define commands (UI → Core), events (Core → UI) and their message schema.
  Result: a protocol spec with examples · Deps: P1.1, P0.15 · Priority: Critical · Scope: MVP · Done when: every action in the browser screen maps to a message, and each message has a schema.
  > **Beginner how-to:** List every click in the browser screen as a command and every state change as an event. Write them as JSON examples in `docs/protocol.md`.

- [ ] **P1.9 Configuration storage design** — file format, location, schema, versioning and migration.
  Result: a config spec · Deps: P1.2 · Priority: High · Scope: MVP · Done when: a sample config round-trips through the schema validator.
  > **Beginner how-to:** Choose TOML or JSON. Write a sample config file and a matching schema. Check the sample against the schema with a validator tool.

- [ ] **P1.10 Profile data storage design** — history, bookmarks, sessions, downloads, search history: format, location and per-profile separation.
  Result: a storage spec · Deps: P1.2 · Priority: High · Scope: MVP · Done when: each data type has a location, format and migration rule.
  > **Beginner how-to:** Plan folders like `~/.local/share/carbon/profiles/<name>/`, with one file or table per data type. Document it in `docs/storage.md`.

- [ ] **P1.11 Mod API definition** — the surface a mod can use: components, events, storage, and permissions. Define versioning.
  Result: an API draft with version policy · Deps: P1.7, P1.6 · Priority: High · Scope: MVP · Done when: a sample mod can be written against the draft on paper.
  > **Beginner how-to:** List each function a mod may call and its permission in `docs/mod-api.md`. Add an `api_version` field to the design.

- [ ] **P1.12 Security boundaries** — which code runs with which privileges: engine content, Core, UI, mods. Define what each may access.
  Result: a trust-boundary diagram and table · Deps: P1.8, P1.7 · Priority: Critical · Scope: MVP · Done when: every cross-boundary call is listed with its check.
  > **Beginner how-to:** Make a table in `docs/security-boundaries.md`: for engine content, Core, UI and mods, list what each may read and call. Add a simple box diagram.

- [ ] **P1.13 Compatibility requirements** — which engine, OS and mod API versions are supported, and for how long.
  Result: a compatibility policy · Deps: P0.9, P1.11 · Priority: Medium · Scope: MVP · Done when: a mod can declare the versions it supports, and Core checks them.
  > **Beginner how-to:** Write `docs/compatibility.md`: a support window for each engine, OS and API version, and a rule for refusing incompatible mods.

- [ ] **P1.14 Layout switching and state preservation rules** — what carries over when switching layouts (tabs, workspace, scroll, pinned state).
  Result: a rules table · Deps: P1.4, P1.5 · Priority: High · Scope: MVP · Done when: each piece of state is marked preserved or reset, with a reason.
  > **Beginner how-to:** Make a table with one row per piece of state (tabs, scroll, workspace, pinned). Mark each preserved or reset, with a short reason.

### PHASE 2 — Technology Stack

*Goal: choose technologies with recorded trade-offs. Do not assume every component must be Rust.*

- [ ] **P2.1 Browser engine** — link to the decision in P0.14 and record its trade-offs (fork cost, licence, Linux fit, embedding API).
  Result: stack entry · Deps: P0.14 · Priority: Critical · Scope: MVP · Done when: the entry links to the decision record.
  > **Beginner how-to:** Write one short entry in `docs/stack.md`: options, the choice, two reasons, one trade-off. Link to the decision record from P0.14.

- [ ] **P2.2 UI framework** — weft/Blitz (current) or another toolkit, per P0.15. Record what weft gives us (one-file HTML/CSS/Rust) and what it costs (see §1 limitations).
  Result: stack entry · Deps: P0.15 · Priority: Critical · Scope: MVP · Done when: entry lists trade-offs with the limitation IDs from P0.11.
  > **Beginner how-to:** Write a `docs/stack.md` entry for the UI framework: options, weft choice, and the limit IDs from P0.11 that it causes.

- [ ] **P2.3 Programming language policy** — decide the language per component (Core, UI, mod host, installer, build tooling). Rust is a candidate for Core and UI, not a requirement everywhere.
  Result: a per-component language table · Deps: P1.1 · Priority: High · Scope: MVP · Done when: each component has one language and the reason.
  > **Beginner how-to:** Make a table in `docs/stack.md`: component (Core, UI, mod host, installer, tooling) against language, with one reason each.

- [ ] **P2.4 Backend architecture** — process model: Core process, UI process, engine processes, mod host. Decide who talks to whom over what.
  Result: a process diagram · Deps: P1.8, P1.12 · Priority: High · Scope: MVP · Done when: each process has a start/stop rule and a crash policy.
  > **Beginner how-to:** Draw the processes (Core, UI, engine, mod host) and arrows in `docs/stack.md`. For each process, write how it starts, stops and what happens when it crashes.

- [ ] **P2.5 Storage** — choose the store for history, bookmarks and sessions (for example SQLite) and for config (for example TOML or JSON). Record the trade-offs.
  Result: stack entry · Deps: P1.9, P1.10 · Priority: High · Scope: MVP · Done when: a benchmark or example shows the chosen store works with a 100k-row history.
  > **Beginner how-to:** Create a test SQLite file with 100,000 fake history rows (a small Rust program using `rusqlite`). Time a search. Write the result and your pick in `docs/stack.md`.

- [ ] **P2.6 Networking** — which networking stack Core uses (the engine's, or its own), and how DNS and proxy settings reach it.
  Result: stack entry · Deps: P2.1, P10.1 · Priority: Medium · Scope: MVP · Done when: DNS and proxy settings can be applied to one request in a test.
  > **Beginner how-to:** Write what networking library Core uses and how DNS and proxy settings reach it. Test one request with a chosen DNS setting using `dig` or a DNS test site.

- [ ] **P2.7 Mod runtime implementation** — the concrete runtime, chosen from P1.7's model.
  Result: stack entry · Deps: P1.7 · Priority: Critical · Scope: MVP · Done when: a runtime is chosen and runs a "hello" mod.
  > **Beginner how-to:** Pick the mod runtime from P1.7. Make a tiny 'hello' mod that runs, and record the choice in `docs/stack.md`.

- [ ] **P2.8 Configuration system implementation** — the library that reads and validates config.
  Result: stack entry · Deps: P1.9 · Priority: Medium · Scope: MVP · Done when: an invalid config is rejected with a clear error.
  > **Beginner how-to:** Choose a config library (for example `serde` with `toml`). Write a test that loads a bad config file and check it gives a clear error.

- [ ] **P2.9 Installer technology** — how the installer is built (a small UI, or a CLI). Keep it minimal.
  Result: stack entry · Deps: P11.1 · Priority: Medium · Scope: MVP · Done when: the installer runs on the first OS from P0.12.
  > **Beginner how-to:** Choose the installer type (small window or CLI) and write it in `docs/stack.md`. Test it on the first OS from P0.12.

- [ ] **P2.10 Build system** — cargo, weftc, CI. Remove the local-path dependency (HK.6).
  Result: documented build · Deps: HK.6 · Priority: High · Scope: MVP · Done when: CI builds a clean checkout.
  > **Beginner how-to:** Make CI: add `.github/workflows/ci.yml` that runs `cargo build` and `cargo test` on each push. Fix the local path first (HK.6). Check the green tick on GitHub.

- [ ] **P2.11 Testing stack** — unit, integration, UI and end-to-end tools.
  Result: stack entry · Deps: P2.2, P2.10 · Priority: Medium · Scope: MVP · Done when: one test runs in CI for each layer.
  > **Beginner how-to:** Pick test tools (cargo test, plus a screenshot tool for UI). Add one test that runs in CI for each layer and note the tools in `docs/stack.md`.

- [ ] **P2.12 Packaging** — how Carbon is packaged for Arch (PKGBUILD) and later for others.
  Result: stack entry · Deps: P2.10, P0.12 · Priority: High · Scope: MVP · Done when: a PKGBUILD builds on a clean Arch machine.
  > **Beginner how-to:** Write a `PKGBUILD` file. Build it in a clean chroot with `extra-x86_64-build` (from the `devtools` package). Confirm the package builds.

### PHASE 3 — Basic Browser Foundation

*Goal: a working browser core, independent of layout.*

- [ ] **P3.1 Launch the engine in a window** — start the chosen engine and show a blank page in the Carbon window.
  Result: a window that opens and closes cleanly · Deps: P0.14, P0.15, P2.4 · Priority: Critical · Scope: MVP · Done when: launch and quit run 20 times with no crash.
  > **Beginner how-to:** Create a minimal window using the engine from P0.14 inside the Carbon crate. Run `cargo run` 20 times, open and close each time, and check for crashes.

- [ ] **P3.2 Render a real website (M1)** — render a non-trivial site inside the window.
  Result: a real page visible · Deps: P3.1 · Priority: Critical · Scope: MVP · Done when: a chosen test site renders with its text, images and layout, and a screenshot is kept.
  > **Beginner how-to:** Load a documentation site you pick. Take a screenshot (`grim` on Wayland or `import` on X11) and save it as `docs/screenshots/m1.png`. Note the date in the commit.

- [ ] **P3.3 URL navigation** — load a typed URL in the current tab.
  Result: typed address loads · Deps: P3.2 · Priority: Critical · Scope: MVP · Done when: `https://` and `http://` URLs load, and a bad URL shows the error state.
  > **Beginner how-to:** Add a function that adds `https://` when the input has no scheme, then calls the engine's load method. Test `https://example.com`, `http://localhost:8000` and `not a url`.

- [ ] **P3.4 Address bar (core behaviour)** — text input that holds the current URL and submits to navigation. Note weft limits: no placeholder, IME untested.
  Result: working address field · Deps: P3.3, P2.2 · Priority: Critical · Scope: MVP · Done when: typing, submitting and reloading the field value all work.
  > **Beginner how-to:** Make a text input bound to the current URL. Submitting it (Enter) navigates. Keep the field updated when the page changes. Note the weft limits (no placeholder, IME) in the test notes.

- [ ] **P3.5 Back and forward** — navigate history within a tab.
  Result: back and forward buttons work · Deps: P3.3 · Priority: Critical · Scope: MVP · Done when: back and forward match the engine's history for 10 navigations.
  > **Beginner how-to:** Wire the back and forward buttons to the engine's `go_back` and `go_forward`. Click each 10 times across pages and compare with the page's history.

- [ ] **P3.6 Reload and stop** — reload the page, and stop a loading page.
  Result: reload and stop work · Deps: P3.3 · Priority: High · Scope: MVP · Done when: both work on a slow page.
  > **Beginner how-to:** Wire reload and stop to the engine's `reload` and `stop_loading`. Test on a slow page: reload works, and stop halts loading.

- [ ] **P3.7 Tab creation and closing** — create a tab and close it.
  Result: tabs open and close · Deps: P3.2 · Priority: Critical · Scope: MVP · Done when: closing the last tab behaves per a written rule.
  > **Beginner how-to:** Add `create_tab()` and `close_tab(id)` functions in Core. Decide what closing the last tab does (for example, open a new tab page) and write it in `docs/behaviour.md`.

- [ ] **P3.8 Multiple tabs with independent state** — each tab keeps its own page, history and scroll.
  Result: tabs do not share state · Deps: P3.7 · Priority: Critical · Scope: MVP · Done when: 10 tabs keep separate history and scroll positions.
  > **Beginner how-to:** Give each tab its own engine view. Show only the active one. Open 10 tabs with different URLs, switch between them and check each keeps its scroll and history.

- [ ] **P3.9 Browser profiles** — separate data directories for cookies, history and bookmarks.
  Result: two profiles do not share data · Deps: P1.10, P3.1 · Priority: High · Scope: MVP · Done when: a profile created in one is invisible in the other.
  > **Beginner how-to:** Pass a separate data folder to the engine for each profile. Create two profiles, log into a test site in one, and check the other is logged out.

- [ ] **P3.10 Basic history** — record visited pages and show them.
  Result: history list · Deps: P3.3, P1.10 · Priority: High · Scope: MVP · Done when: history persists across restarts.
  > **Beginner how-to:** Create a SQLite table `history(url, title, visited_at)`. Insert a row when a page finishes loading. Restart the app and list the rows to confirm they remain.

- [ ] **P3.11 Bookmarks** — add, remove and list bookmarks.
  Result: bookmarks persist · Deps: P3.3, P1.10 · Priority: High · Scope: MVP · Done when: a bookmark survives a restart.
  > **Beginner how-to:** Create a SQLite table `bookmarks(url, title, folder)`. Add a bookmark button that inserts a row. Restart and check it is listed.

- [ ] **P3.12 Downloads** — download a file to a chosen folder. Note: weft has no file dialogs (see R4), so this needs an engine-side or OS-side path.
  Result: a file downloads · Deps: P3.2, P0.14 · Priority: High · Scope: MVP · Done when: a 100 MB file downloads and its checksum matches.
  > **Beginner how-to:** Use the engine's download event and save into `~/Downloads`. Download a 100 MB test file and compare checksums with `sha256sum` on both.

- [ ] **P3.13 Persistent sessions** — restore open tabs after restart.
  Result: tabs come back after restart · Deps: P3.8, P3.9 · Priority: High · Scope: MVP · Done when: a restart restores the same tabs and active tab.
  > **Beginner how-to:** After each tab change, write the tab list (url, workspace, pinned) to a JSON file. Relaunch the app and check the tabs return.

- [ ] **P3.14 Crash-safe session save** — save session state on change, so a crash loses at most the last change.
  Result: session file survives a kill -9 · Deps: P3.13 · Priority: High · Scope: MVP · Done when: a killed process restores its tabs.
  > **Beginner how-to:** Write the session file to a temporary name first, then rename it over the real file (a safe write). Open 5 tabs, run `kill -9` on the app, relaunch, and check the tabs return.

### PHASE 4 — Native UI

*Goal: the two native layouts, built on the shared state from P1.4. Both are MVP.*

#### 4A — Vertical layout (Zen-inspired)

- [ ] **P4A.1 Sidebar shell** — the sidebar frame, bound to the shared state.
  Result: sidebar shows tabs from state · Deps: P1.5, P3.8 · Priority: Critical · Scope: MVP · Done when: a tab created in Core appears in the sidebar within one frame.
  > **Beginner how-to:** Bind the sidebar list to the tab list from state (`w-for` over the tabs). Create a tab in Core and confirm it appears in the sidebar.

- [ ] **P4A.2 Vertical tabs** — list tabs vertically with title and favicon.
  Result: tabs listed vertically · Deps: P4A.1 · Priority: Critical · Scope: MVP · Done when: a list of 200 tabs scrolls smoothly.
  > **Beginner how-to:** List the tabs vertically in the sidebar with title and a letter icon. Open 200 tabs and scroll to check it stays smooth.

- [ ] **P4A.3 Collapsible sidebar** — collapse to a rail and expand back.
  Result: collapse and expand · Deps: P4A.1 · Priority: High · Scope: MVP · Done when: state persists across restart.
  > **Beginner how-to:** Add a `sidebar_open` field and a toggle button. Save it to config so a restart keeps the state.

- [ ] **P4A.4 Resizable sidebar** — drag the edge to resize, within a min and max.
  Result: sidebar width changes · Deps: P4A.1 · Priority: High · Scope: MVP · Done when: the width is clamped and persists. Note: the prototype cycles widths by button, not drag.
  > **Beginner how-to:** Weft has no drag events yet, so keep the width-cycle button for MVP and record it as a limit. Clamp the width between a minimum and maximum.

- [ ] **P4A.5 Workspaces in the sidebar** — switch workspace, each with its own tabs.
  Result: workspace switch shows its tabs · Deps: P1.4, P3.8 · Priority: High · Scope: MVP · Done when: switching workspace does not change other workspaces' tabs.
  > **Beginner how-to:** Filter tabs by the `ws` field, and set the current workspace on click. Switch workspaces and confirm other workspaces' tabs did not change.

- [ ] **P4A.6 Pinned tabs** — pinned area at the top of the sidebar.
  Result: pinning moves a tab · Deps: P4A.2 · Priority: High · Scope: MVP · Done when: pinned tabs survive restart.
  > **Beginner how-to:** Set `pinned = true` on a tab and show it in the pinned area at the top. Restart and confirm pins remain.

- [ ] **P4A.7 Tab groups** — group tabs under a name.
  Result: groups collapse and expand · Deps: P4A.2 · Priority: Medium · Scope: MVP · Done when: a group survives restart.
  > **Beginner how-to:** Group tabs by the `group` field, with a collapse toggle. Restart and check the group is still there.

- [ ] **P4A.8 Navigation toolbar (vertical)** — back, forward, reload, in the sidebar or the top of the browser area.
  Result: toolbar works · Deps: P3.5, P3.6 · Priority: High · Scope: MVP · Done when: all three buttons work in the vertical layout.
  > **Beginner how-to:** Connect the back, forward and reload buttons to the Core commands from P3.5 and P3.6. Test each in the vertical layout.

- [ ] **P4A.9 Address bar (vertical)** — address bar placed for the vertical layout.
  Result: address bar works · Deps: P3.4, P4A.8 · Priority: High · Scope: MVP · Done when: the same URL loads from either layout.
  > **Beginner how-to:** Use the shared address-bar component from P4C.3 in the vertical layout. Do not copy the code. Load a URL from it.

- [ ] **P4A.10 Context menus (vertical)** — right-click menus on tabs and the sidebar.
  Result: menus open · Deps: P4A.2, P2.2 · Priority: Medium · Scope: MVP · Done when: each menu item runs its action. Note: weft gives no mouse position, so menus need a different approach (see R4).
  > **Beginner how-to:** Weft gives no mouse position, so add a small menu button per tab that opens a menu. Click each menu item and check its action.

#### 4B — Horizontal layout

- [ ] **P4B.1 Horizontal tab strip** — tabs in a row across the top.
  Result: tabs in a strip · Deps: P1.5, P3.8 · Priority: Critical · Scope: MVP · Done when: a strip holding 30 tabs scrolls or overflows as specified.
  > **Beginner how-to:** Bind the tab strip to the tab list. Make overflow scroll sideways. Open 30 tabs and check.

- [ ] **P4B.2 Navigation toolbar (horizontal)** — back, forward, reload.
  Result: toolbar works · Deps: P3.5, P3.6 · Priority: High · Scope: MVP · Done when: all three work.
  > **Beginner how-to:** Connect back, forward and reload in the horizontal toolbar to the same Core commands as P4A.8.

- [ ] **P4B.3 Address bar (horizontal)** — address bar in the toolbar.
  Result: address bar works · Deps: P3.4, P4B.2 · Priority: High · Scope: MVP · Done when: URL loads from the bar.
  > **Beginner how-to:** Put the shared address-bar component (P4C.3) in the horizontal toolbar. Load a URL from it.

- [ ] **P4B.4 Pinned tabs (horizontal)** — pinned tabs at the start of the strip.
  Result: pinned tabs survive restart · Deps: P4B.1 · Priority: High · Scope: MVP · Done when: pinning moves the tab.
  > **Beginner how-to:** Set `pinned` and show pinned tabs first in the strip. Restart and check.

- [ ] **P4B.5 Tab groups (horizontal)** — group tabs in the strip.
  Result: groups show in the strip · Deps: P4B.1 · Priority: Medium · Scope: MVP · Done when: a group survives restart.
  > **Beginner how-to:** Group tabs in the strip using the `group` field. Restart and check the group survives.

- [ ] **P4B.6 Workspaces (horizontal)** — switch workspace from the horizontal UI.
  Result: workspace switch works · Deps: P4A.5 · Priority: High · Scope: MVP · Done when: parity with P4A.5.
  > **Beginner how-to:** Add the workspace switcher to the horizontal toolbar, reusing the logic from P4A.5.

- [ ] **P4B.7 Bookmarks toolbar** — a toolbar of bookmarks under the address bar.
  Result: bookmarks shown and opened · Deps: P3.11 · Priority: Medium · Scope: MVP · Done when: a bookmark opens with one click.
  > **Beginner how-to:** List bookmarks from the bookmarks table (P3.11) as buttons under the address bar. Click one and check it opens.

- [ ] **P4B.8 Context menus (horizontal)** — right-click on tabs and toolbar.
  Result: menus open · Deps: P4B.1 · Priority: Medium · Scope: MVP · Done when: each item runs its action.
  > **Beginner how-to:** Add a per-tab menu button to the strip. Test each item.

#### 4C — Shared layout behaviour

- [ ] **P4C.1 Switch between layouts** — change layout at runtime, without losing state.
  Result: layout switch · Deps: P4A.1, P4B.1, P1.14 · Priority: Critical · Scope: MVP · Done when: 50 switches in a row keep the same tabs, pages and active tab.
  > **Beginner how-to:** Add a `layout` field and a 'switch layout' command. Write a loop that switches 50 times and check tabs and active tab stay the same.

- [ ] **P4C.2 Preserve browser state across layouts** — tabs, scroll, workspace and pinned state carry over.
  Result: state preserved · Deps: P4C.1 · Priority: Critical · Scope: MVP · Done when: P1.14 rules are tested.
  > **Beginner how-to:** Work through the table from P1.14 row by row. For each row, switch layout and check the state is preserved or reset as written.

- [ ] **P4C.3 Shared component architecture** — the components both layouts use (address bar, tab model, menus) are written once.
  Result: no duplicated component code · Deps: P1.6, P4A.9, P4B.3 · Priority: High · Scope: MVP · Done when: a code review finds no duplicated address-bar or menu logic.
  > **Beginner how-to:** Move the address bar and menu code into one file under `frontend/components/`, used by both layouts. Run `grep` for the old copies and delete them.

- [ ] **P4C.4 Responsive behaviour** — define what changes at narrow window widths (sidebar collapses, toolbar wraps).
  Result: breakpoints defined · Deps: P4A.3, P4B.2 · Priority: Medium · Scope: MVP · Done when: each breakpoint has a tested layout at 800, 1200 and 1920 px wide.
  > **Beginner how-to:** Write the breakpoints (for example: below 900 px the sidebar collapses) in `docs/layouts.md`. Resize the window to 800, 1200 and 1920 px and check each.

- [ ] **P4C.5 Layout presets (Config only)** — the layout choice is also a setting in the installer and Config. Keep the storage in one place.
  Result: one setting key · Deps: P1.9, P11.2 · Priority: Medium · Scope: MVP · Done when: installer and Config read and write the same key.
  > **Beginner how-to:** Store `layout` in the config key from P1.9. Make the installer and Config both read and write that same key.

### PHASE 5 — Search and Navigation

- [ ] **P5.1 Default search engine selection** — choose the default engine, used when the address bar text is not a URL.
  Result: default engine used for queries · Deps: P3.4 · Priority: Critical · Scope: MVP · Done when: a query goes to the chosen engine, and changing the default changes the next query.
  > **Beginner how-to:** Add a `default_engine` field. When input is not a URL, build the search URL by replacing `%s` with the URL-encoded text. Test: 'cats' goes to the default engine.

- [ ] **P5.2 Search engine manager** — list, enable, disable and reorder engines.
  Result: manager screen works · Deps: P5.1 · Priority: High · Scope: MVP · Done when: changes persist across restart.
  > **Beginner how-to:** Build a list screen with enable, disable and up/down buttons. Save the order to config. Restart and check.

- [ ] **P5.3 Custom search engine support** — add an engine by name, shortcut and URL template with `%s`.
  Result: custom engine works · Deps: P5.2 · Priority: High · Scope: MVP · Done when: a template with and without `%s` is validated, and the custom engine is used.
  > **Beginner how-to:** When adding a custom engine, check the URL template contains `%s` and starts with `https://`. Test one good and one bad template.

- [ ] **P5.4 Search shortcuts (`!bangs`)** — type a shortcut to use one engine for one query.
  Result: `!k cats` uses Kagi once · Deps: P5.2 · Priority: Medium · Scope: MVP · Done when: each built-in shortcut works and conflicts are rejected.
  > **Beginner how-to:** If input starts with `!shortcut `, route the query to that engine once. Reject duplicate shortcuts. Test each built-in shortcut.

- [ ] **P5.5 Search suggestions** — show suggestions as you type. Needs a per-engine suggest endpoint and an explicit privacy choice (suggestions leak what is typed).
  Result: suggestions list · Deps: P5.1, P10.2 · Priority: Medium · Scope: Post · Done when: suggestions come from one engine, and the privacy setting turns them off.
  > **Beginner how-to:** Post task. Choose one engine's suggest endpoint, check its terms, and add an off switch. Test that off sends no requests.

- [ ] **P5.6 URL detection** — decide whether text is a URL or a search.
  Result: correct decision for 50 test inputs · Deps: P3.4 · Priority: Critical · Scope: MVP · Done when: a fixed test set passes, including `localhost:8080`, IPs and unicode hosts.
  > **Beginner how-to:** Write the rule: has a scheme, or a dot without spaces, or `localhost`, or an IP is a URL. Put 50 test inputs and expected results in `tests/url_detect.txt`, and check them with a test.

- [ ] **P5.7 Address bar autocomplete** — complete URLs from history and bookmarks.
  Result: inline completion · Deps: P3.10, P3.11 · Priority: Medium · Scope: Post · Done when: a typed prefix completes from history.
  > **Beginner how-to:** Post task. Match the typed prefix against history and bookmarks and complete inline. Test that `gith` completes a visited GitHub URL.

- [ ] **P5.8 Search history** — record search queries, with a clear and an off switch.
  Result: query list · Deps: P5.1, P1.10 · Priority: Low · Scope: Post · Done when: off means nothing is written.
  > **Beginner how-to:** Post task. Add a search-history table. With the off switch on, write nothing. Test that the table stays empty.

- [ ] **P5.9 Search engine per workspace** — each workspace can use its own engine (the prototype has the field; see HK.4).
  Result: workspace engine overrides the default · Deps: P5.1, P4A.5 · Priority: Medium · Scope: MVP · Done when: a query in workspace A and workspace B use their own engines.
  > **Beginner how-to:** After HK.4, make the workspace's `search_engine` override `default_engine` when set. Test two workspaces with different engines.

### PHASE 6 — Core Browser Features

*Split into MVP and later. Only the MVP column is needed for first release.*

| ID | Feature | Scope | Priority | Deps | Done when |
|---|---|---|---|---|---|
| P6.1 | Session restoration | MVP | High | P3.13 | Covered by P3.13/P3.14; verify here |
| P6.2 | Privacy controls (basic: clear data, off-switches) | MVP | High | P1.10, P10.2 | Clear-data removes history, cookies and sessions |
| P6.3 | Cookie management (view, delete, per-site) | MVP | High | P3.9 | Delete one site's cookies and reload: logged out |
| P6.4 | Permission management (camera, mic, location, notifications) | MVP | High | P10.3 | Each permission can be set per site, and the setting persists |
| P6.5 | PDF viewer (engine built-in if available, otherwise external) | MVP | Medium | P0.14 | A PDF opens in a tab |
| P6.6 | Developer tools (engine's inspector, launched from a menu) | MVP | Medium | P0.14 | The inspector opens for a page |
| P6.7 | Password manager | Post | High | P10.4 | Save, fill and delete one login. Needs secure storage (P10.4) first |
| P6.8 | Extension manager | Post | High | P0.10, P1.11 | Install, enable, disable and remove one extension |
| P6.9 | Ad and tracker blocking | Post | High | P0.14, P10.5 | Blocks a test list and a test page shows the blocked count |
| P6.10 | Reader mode | Post | Medium | P0.14 | A test article shows in reader view |
| P6.11 | Split view | Post | Medium | P4C.1 | Two pages side by side, divider resizes |
| P6.12 | Picture-in-picture | Future | Low | P0.14 | Video continues in a floating window (engine-dependent) |
| P6.13 | Translation | Future | Low | P0.14 | One page translates on request (engine or service dependent; needs a privacy review) |

### PHASE 7 — Carbon Modules

*Gated by P1.7 (mod runtime). Do not start P7.4–P7.13 before P1.7 is decided.*

- [ ] **P7.1 Module architecture** — how modules plug into the shell and core. Depends on P1.6, P1.7.
  Result: architecture note · Deps: P1.6, P1.7 · Priority: Critical · Scope: MVP · Done when: each slot in P1.6 has a module entry point.
  > **Beginner how-to:** Draw one diagram in `docs/modules.md` showing how a module plugs into each slot from P1.6.

- [ ] **P7.2 Module manifest format** — name, version, API version, slots, permissions, dependencies.
  Result: manifest spec and validator · Deps: P1.11, P1.13 · Priority: Critical · Scope: MVP · Done when: a valid and an invalid manifest are tested.
  > **Beginner how-to:** Create `carbon-module.toml` with name, version, api_version, slots, permissions and dependencies. Write a JSON Schema and check one valid and one invalid file against it.

- [ ] **P7.3 Component replacement interfaces** — the exact contracts a module implements for each slot.
  Result: interface spec · Deps: P1.6, P7.1 · Priority: Critical · Scope: MVP · Done when: a module can replace one slot on paper.
  > **Beginner how-to:** For each slot, write the function signature a module must provide in `docs/mod-api.md`. Make a sample module that compiles against it.

- [ ] **P7.4 Module lifecycle** — install, load, enable, disable, unload, uninstall states.
  Result: state machine · Deps: P7.1, P2.4 · Priority: High · Scope: MVP · Done when: every transition is tested.
  > **Beginner how-to:** Write the states (installed, enabled, loaded, disabled, failed, removed) as a Rust `enum`. Add a unit test for each transition with `cargo test`.

- [ ] **P7.5 Dependency management** — modules that need other modules.
  Result: resolver · Deps: P7.2 · Priority: Medium · Scope: Post · Done when: a missing dependency is reported and not loaded.
  > **Beginner how-to:** Post task. Resolve dependencies by name and version. Test that a missing dependency is refused.

- [ ] **P7.6 Compatibility checking** — refuse modules whose API version does not match.
  Result: check at load · Deps: P7.2, P1.13 · Priority: High · Scope: MVP · Done when: an incompatible module is refused with a message.
  > **Beginner how-to:** Compare the module's `api_version` with Core's before loading. Test one mismatched module and check it is refused with a message.

- [ ] **P7.7 Module permissions** — declared permissions, asked at install.
  Result: permission prompt · Deps: P7.2, P10.6 · Priority: Critical · Scope: MVP · Done when: a module cannot use a permission it did not declare.
  > **Beginner how-to:** Make the module list its permissions. Ask the user to approve at install. Test that a call outside the approved permissions fails.

- [ ] **P7.8 Module installation** — install from a local file.
  Result: install works · Deps: P7.2, P7.4 · Priority: High · Scope: MVP · Done when: one local module installs and shows in the list.
  > **Beginner how-to:** After checking the manifest and permissions, copy the module folder into the modules directory. Test that one local module installs and appears in the list.

- [ ] **P7.9 Module removal** — remove a module and its data (with confirmation).
  Result: removal works · Deps: P7.8 · Priority: High · Scope: MVP · Done when: no files remain after removal.
  > **Beginner how-to:** Delete the module folder and its data after a confirmation prompt. Check nothing is left in the folder.

- [ ] **P7.10 Module updates** — update a module to a new version.
  Result: update works · Deps: P7.8 · Priority: Medium · Scope: Post · Done when: old version is replaced and rollback is possible.
  > **Beginner how-to:** Post task. Install the new version beside the old one, switch to it, and keep the old one for rollback. Test a version bump.

- [ ] **P7.11 Module configuration** — each module exposes settings to Config.
  Result: settings shown · Deps: P7.3, P9.2 · Priority: Medium · Scope: MVP · Done when: a module's setting changes its behaviour.
  > **Beginner how-to:** Store each module's settings in its own config section. Show them in Config. Change one and check the behaviour changes.

- [ ] **P7.12 Module isolation** — a module crash or bad output does not crash Core. See P10.7.
  Result: isolation tested · Deps: P2.4, P7.4 · Priority: Critical · Scope: MVP · Done when: a module that panics leaves Core running.
  > **Beginner how-to:** Catch panics from a module (`std::panic::catch_unwind`), or run the module as a separate process. Test a deliberately panicking module: Core must keep running.

- [ ] **P7.13 Error handling and recovery** — disable a failing module and show what happened.
  Result: recovery path · Deps: P7.12 · Priority: High · Scope: MVP · Done when: three crashes disable the module with a notice.
  > **Beginner how-to:** Count crashes per module in memory. After three, disable it and show a notice. Test with three deliberate crashes.

### PHASE 8 — Carbon Bonds / Carbon Lab

*Post-MVP. The current Bonds screen is a visual prototype only.*

- [ ] **P8.1 Marketplace architecture** — how Bonds (the store), Lab (the catalog) and the module repository fit. Deps: P7.8.
  Result: architecture note · Priority: High · Scope: Post · Done when: data flows are drawn for install and update.
  > **Beginner how-to:** Post task. Draw the install and update flows in `docs/bonds.md`.

- [ ] **P8.2 Module repository format** — index file, package format, versioning.
  Result: format spec · Deps: P7.2, P8.1 · Priority: High · Scope: Post · Done when: a local repo with two modules is readable.
  > **Beginner how-to:** Write an `index.json` listing modules with version, url, sha256 and api_version. Create a local index with two entries and read it in the app.

- [ ] **P8.3 Search and discovery** — search the index by name and tag.
  Result: search works on a local index · Deps: P8.2 · Priority: Medium · Scope: Post · Done when: 1,000 entries search under 100 ms.
  > **Beginner how-to:** Filter the index by name and tag. Generate 1,000 fake entries and check the search takes under 100 ms.

- [ ] **P8.4 Categories** — assign and browse categories.
  Result: browse by category · Deps: P8.2 · Priority: Low · Scope: Post · Done when: each module has one category.
  > **Beginner how-to:** Add a `category` field to each module and a browse-by-category view.

- [ ] **P8.5 Module previews** — screenshots or a live preview of a module.
  Result: preview shown · Deps: P8.2 · Priority: Low · Scope: Post · Done when: a preview loads from the index.
  > **Beginner how-to:** Store a screenshot URL in the index and show it in the module detail view. Check one loads.

- [ ] **P8.6 Installation from the repo** — install a module from the index (uses P7.8).
  Result: install from index · Deps: P8.2, P7.8 · Priority: High · Scope: Post · Done when: one module installs from a repo.
  > **Beginner how-to:** Download the module, check its sha256 against the index, then run the P7.8 install. Test one module end to end.

- [ ] **P8.7 Updates from the repo** — check and apply updates (uses P7.10).
  Result: update from index · Deps: P8.6, P7.10 · Priority: Medium · Scope: Post · Done when: an older module is updated.
  > **Beginner how-to:** Compare installed versions with the index. Show an update button when the index is newer. Test with an older module.

- [ ] **P8.8 Dependency resolution** — resolve dependencies from the index (uses P7.5).
  Result: resolver with index · Deps: P8.6, P7.5 · Priority: Medium · Scope: Post · Done when: a chain of three dependencies installs.
  > **Beginner how-to:** Follow each dependency listed in the index to install it first. Test a chain of three.

- [ ] **P8.9 Compatibility indicators** — show which modules match the installed Core version.
  Result: indicator shown · Deps: P7.6, P8.2 · Priority: Medium · Scope: Post · Done when: an incompatible module is marked.
  > **Beginner how-to:** Compare the module's api_version with Core's and show a badge when they differ. Test one incompatible module.

- [ ] **P8.10 Permission summaries** — show a plain-language summary before install.
  Result: summary shown · Deps: P7.7, P8.6 · Priority: High · Scope: Post · Done when: each permission maps to a readable sentence.
  > **Beginner how-to:** Map each permission to a plain sentence shown before install. Check one module's summary reads correctly.

- [ ] **P8.11 Official and community repositories** — support more than one repo, with the official one first.
  Result: repo list · Deps: P8.2 · Priority: Medium · Scope: Post · Done when: a second repo can be added and removed.
  > **Beginner how-to:** Store a list of repositories in config, official first. Add and remove a second repo and check.

- [ ] **P8.12 Signing and verification** — sign modules and verify on install. See P10.8.
  Result: signed module installs; unsigned is refused · Deps: P10.8 · Priority: Critical · Scope: Post · Done when: a tampered module is rejected.
  > **Beginner how-to:** Sign `index.json` and each module with `minisign`. Verify before install. Test that a tampered file is refused.

### PHASE 9 — Carbon Config

*Post-MVP for the full studio. The MVP needs only the basic appearance settings, which are in P4C.5 and P9.2.*

- [ ] **P9.1 Design the configuration studio** — layout of the Config screen, based on the prototype and mockups. Deps: P1.9.
  Result: design spec · Priority: Medium · Scope: Post · Done when: the spec names every setting and its owner module.
  > **Beginner how-to:** Write `docs/config-studio.md`: list each setting and the module that owns it.

- [ ] **P9.2 Appearance settings (MVP subset)** — theme (light, dark, system) and accent, persisted.
  Result: theme and accent apply and persist · Deps: P1.9, P4C.5 · Priority: High · Scope: MVP · Done when: a restart keeps the chosen theme.
  > **Beginner how-to:** Add `theme` (light, dark, system) and `accent` to config. Apply them at start. Restart and check the theme stays.

- [ ] **P9.3 Component hierarchy** — the tree of replaceable parts shown in Config. Deps: P1.6, P9.1.
  Result: hierarchy shown · Priority: Medium · Scope: Post · Done when: the tree matches the slots in P1.6.
  > **Beginner how-to:** Build a tree view that mirrors the slots from P1.6. Check it matches the list in that file.

- [ ] **P9.4 Component replacement from Config** — choose a module for a slot. Deps: P9.3, P7.3.
  Result: slot changes module · Priority: High · Scope: Post · Done when: the chosen module renders in the slot.
  > **Beginner how-to:** Add a dropdown per slot listing modules that provide it. Choose one and check the slot changes.

- [ ] **P9.5 Enable and disable controls** — toggle a component or module. Deps: P7.4.
  Result: toggle works · Priority: High · Scope: Post · Done when: a disabled component is gone and returns when enabled.
  > **Beginner how-to:** Add a switch per module that calls the enable/disable function (P7.4). Turn one off and on and check it disappears and returns.

- [ ] **P9.6 Layout customization** — change sidebar side, width defaults, tab placement. Deps: P4C.5.
  Result: setting applies · Priority: Medium · Scope: Post · Done when: a change applies without restart.
  > **Beginner how-to:** Add settings for sidebar side, default width and tab placement. Change each and check it applies without restart.

- [ ] **P9.7 Live preview** — a preview of the browser as settings change. Deps: P9.2, P9.4.
  Result: preview updates · Priority: Medium · Scope: Post · Done when: a setting shows in the preview within one frame.
  > **Beginner how-to:** Render the preview from the same state the live browser uses. Change a setting and check the preview updates.

- [ ] **P9.8 Configuration import and export** — save and load one config file. Deps: P1.9.
  Result: round trip · Priority: Medium · Scope: Post · Done when: export then import restores identical settings.
  > **Beginner how-to:** Export writes the config file to a chosen path; import reads it back. Export, change a setting, import, and check the original value returns.

- [ ] **P9.9 Restore defaults** — reset one setting or all settings. Deps: P1.9.
  Result: reset works · Priority: Medium · Scope: MVP · Done when: reset returns the default value and is tested.
  > **Beginner how-to:** Add a reset button per setting and one reset-all. Check each returns its default value.

- [ ] **P9.10 Configuration validation** — reject invalid values with a message. Deps: P2.8.
  Result: validator · Priority: High · Scope: MVP · Done when: each invalid example is rejected.
  > **Beginner how-to:** On every save, run the schema check from P1.9 and show the error if it fails. Test each invalid example is rejected.

### PHASE 10 — Privacy, Security and Networking

- [ ] **P10.1 DNS configuration** — choose the DNS resolver. Deps: P2.6.
  Result: DNS choice applied · Priority: Medium · Scope: Post · Done when: a test request uses the chosen resolver.
  > **Beginner how-to:** Pass the chosen DNS server to the networking layer (P2.6). Test with `tcpdump -i any port 53` while loading a page and check the server used.

- [ ] **P10.2 Privacy defaults** — settings for history, search suggestions, telemetry (none by default). Deps: P1.10.
  Result: defaults documented · Priority: Critical · Scope: MVP · Done when: each default is listed and tested.
  > **Beginner how-to:** Write each default (history on, suggestions off, telemetry off) in `docs/privacy.md`. Create a fresh profile and check each default holds.

- [ ] **P10.3 Site permissions** — storage and enforcement of per-site permissions. Deps: P6.4.
  Result: permission store · Priority: High · Scope: MVP · Done when: a denied permission is not granted.
  > **Beginner how-to:** Save per-site permission decisions from P6.4 to a file. Test that a denied permission is not granted on the next visit.

- [ ] **P10.4 Secure credential storage** — store passwords with OS keyring or encryption. Deps: P2.5.
  Result: credentials not in plain text · Priority: Critical · Scope: Post · Done when: a stored password is unreadable from the profile files.
  > **Beginner how-to:** Store passwords with the `keyring` crate (OS secret service). Check the profile folder contains no readable password.

- [ ] **P10.5 Tracking protection** — block lists and their updates. Deps: P6.9.
  Result: lists load · Priority: High · Scope: Post · Done when: a test tracker is blocked.
  > **Beginner how-to:** Load a block list file, and check its signature before use. Test that a test tracker domain is blocked.

- [ ] **P10.6 Permission enforcement for mods** — mods cannot exceed declared permissions. Deps: P7.7, P1.12.
  Result: enforced at each API call · Priority: Critical · Scope: MVP · Done when: a test mod tries an undeclared call and is refused.
  > **Beginner how-to:** Make every mod API call check the mod's permission list first. Test a test mod that calls an undeclared function and check it is refused.

- [ ] **P10.7 Mod sandboxing** — run mods in a restricted environment. Deps: P1.12, P7.12.
  Result: sandbox tested · Priority: Critical · Scope: MVP · Done when: a test mod cannot read files outside its folder. (Feasibility depends on the mod runtime, see R6.)
  > **Beginner how-to:** Run mods in a separate process with access only to their own folder (or use a WASM sandbox). Test that a test mod cannot read `~/.ssh`.

- [ ] **P10.8 Update verification** — verify signatures on Carbon updates.
  Result: signed updates only · Deps: P14.7 · Priority: Critical · Scope: MVP · Done when: a tampered update is refused.
  > **Beginner how-to:** Check the signature of each Carbon update before installing. Test with a changed byte in the update file and check it is refused.

- [ ] **P10.9 Security audit** — third-party review of Core, IPC and mod host. Deps: P10.6, P10.7.
  Result: audit report · Priority: High · Scope: MVP · Done when: all critical findings are fixed.
  > **Beginner how-to:** Give a reviewer the source, the threat model (P10.10) and the protocol doc. Fix every critical finding before M9.

- [ ] **P10.10 Threat model** — list assets, attackers and mitigations. Deps: P1.12.
  Result: threat model document · Priority: Critical · Scope: MVP · Done when: each threat has a mitigation or is accepted.
  > **Beginner how-to:** Write `docs/threat-model.md`: list assets, attackers and mitigations. For each boundary from P1.12, ask what could go wrong (STRIDE: spoofing, tampering, and so on).

### PHASE 11 — Installer

*Keep small. Four choices, as in the spec.*

- [ ] **P11.1 Welcome screen** — first screen of the installer. Deps: P2.9.
  Result: screen shown · Priority: Medium · Scope: MVP · Done when: it appears on first run only.
  > **Beginner how-to:** On start, if no config file exists, show the wizard. Test by deleting the config and checking the wizard shows; second run must skip it.

- [ ] **P11.2 Choose layout** — vertical or horizontal. Deps: P4C.5.
  Result: choice saved · Priority: High · Scope: MVP · Done when: the browser starts in the chosen layout.
  > **Beginner how-to:** Save the layout answer to config. Test the browser opens in the chosen layout.

- [ ] **P11.3 Choose search engine** — from the built-in list, or custom. Deps: P5.2.
  Result: default engine saved · Priority: High · Scope: MVP · Done when: the chosen engine is the default.
  > **Beginner how-to:** List the built-in engines plus a custom option. Save the choice as `default_engine`. Test that the first search uses it.

- [ ] **P11.4 Choose theme** — light, dark or system. Deps: P9.2.
  Result: theme saved · Priority: High · Scope: MVP · Done when: system follows the OS setting.
  > **Beginner how-to:** Save the theme answer. For 'system', read the OS dark-mode setting. Test both light and dark choices.

- [ ] **P11.5 Choose installation mode** — Simple, Advanced, Tinkerer or NERD. Define what each mode changes. Deps: P1.9.
  Result: mode saved · Priority: High · Scope: MVP · Done when: each mode's effect is written down and tested.
  > **Beginner how-to:** Write in `docs/install-modes.md` what Simple, Advanced, Tinkerer and NERD each change. Test each mode writes the expected config values.

- [ ] **P11.6 Install required components** — install Core and required parts.
  Result: working install from the installer · Deps: P2.12 · Priority: Critical · Scope: MVP · Done when: a clean machine gets a working install.
  > **Beginner how-to:** Install the binary and data folders to the paths from P14.3. Test on a clean Arch virtual machine.

- [ ] **P11.7 Generate initial configuration** — write config from the answers. Deps: P1.9, P11.2–P11.5.
  Result: config file · Priority: High · Scope: MVP · Done when: the config validates (P9.10).
  > **Beginner how-to:** Write the answers to a config file and validate it with the P9.10 check.

- [ ] **P11.8 Launch the browser** — start Carbon at the end. Deps: P11.6, P11.7.
  Result: browser opens · Priority: Medium · Scope: MVP · Done when: first launch opens the browser.
  > **Beginner how-to:** At the end of the wizard, start Carbon. Test that the browser opens after install.

### PHASE 12 — Carbon Sync

*Future. Do not start before the MVP is stable.*

- [ ] **P12.1 Sync architecture** — client, server or peer-to-peer, and what is stored where. Deps: P10.10.
  Result: architecture note · Priority: Medium · Scope: Future · Done when: the note names the trust model.
  > **Beginner how-to:** Post task. Write `docs/sync.md` choosing client-server or peer-to-peer, and state who can read the data.

- [ ] **P12.2 Sync bookmarks** — Deps: P12.1, P3.11. Priority: Medium · Scope: Future · Done when: two clients match.
  > **Beginner how-to:** Define the bookmark record format and sync it through the chosen design. Test that two clients end up with the same bookmarks.

- [ ] **P12.3 Sync settings** — Deps: P12.1, P1.9. Priority: Medium · Scope: Future · Done when: a setting change reaches the other client.
  > **Beginner how-to:** Sync settings the same way as P12.2. Change a setting on one client and check it arrives on the other.

- [ ] **P12.4 Sync workspaces** — Deps: P12.1, P4A.5. Priority: Low · Scope: Future · Done when: a workspace appears on the other client.
  > **Beginner how-to:** Sync workspace definitions. Create one on client A and check it appears on client B.

- [ ] **P12.5 Sync installed modules** — Deps: P12.1, P7.8. Priority: Low · Scope: Future · Done when: a module installs on the other client.
  > **Beginner how-to:** Sync the list of installed modules. Install one on client A and check it appears on client B.

- [ ] **P12.6 Conflict handling** — rules for two edits to one item. Deps: P12.2. Priority: Medium · Scope: Future · Done when: a conflict test resolves by the written rule.
  > **Beginner how-to:** Choose last-writer-wins with a conflict copy. Test by editing one bookmark on two clients and check the rule is applied.

- [ ] **P12.7 Secure synced data** — encryption in transit and at rest. Deps: P12.1, P10.4. Priority: Critical · Scope: Future · Done when: the server cannot read a test bookmark.
  > **Beginner how-to:** Encrypt data on the client with a key the server never sees. Test that the server cannot read a test bookmark.

### PHASE 13 — Testing and Optimization

- [ ] **P13.1 Unit tests** — for config, URL detection, search templates, state model. Deps: P2.11. Priority: High · Scope: MVP · Done when: CI runs them on every push.
  > **Beginner how-to:** Write `#[test]` functions for config loading, URL detection and the state model. Run `cargo test`. Add the command to CI (P2.10).
- [ ] **P13.2 Integration tests** — Core with the engine: navigation, tabs, sessions. Deps: P2.11, P3.8. Priority: High · Scope: MVP · Done when: CI runs them.
  > **Beginner how-to:** Write a test that starts Core, opens tabs, navigates, restarts and checks the session. Run it in CI under `xvfb-run` if there is no display.
- [ ] **P13.3 UI tests** — layout switching and address bar. Deps: P4C.1. Priority: Medium · Scope: MVP · Done when: a scripted run passes.
  > **Beginner how-to:** Script a layout switch and an address-bar entry using the engine's automation, or compare screenshots before and after.
- [ ] **P13.4 Browser compatibility tests** — a fixed list of 20 sites loads. Deps: P3.2. Priority: High · Scope: MVP · Done when: the list is recorded with results.
  > **Beginner how-to:** Make `tests/sites.txt` with 20 URLs. Write a script that loads each and records pass or fail in a file.
- [ ] **P13.5 Mod compatibility tests** — a test mod loads on each supported version. Deps: P7.6, P1.13. Priority: High · Scope: MVP · Done when: each version passes.
  > **Beginner how-to:** Build a test mod against each supported api_version. Load each in Carbon and record pass or fail.
- [ ] **P13.6 Security tests** — mod permission and sandbox tests. Deps: P10.6, P10.7. Priority: Critical · Scope: MVP · Done when: they run in CI.
  > **Beginner how-to:** Add the permission-refusal and sandbox tests from P10.6 and P10.7 to CI.
- [ ] **P13.7 Memory profiling** — baseline with 10 tabs. Deps: P3.8. Priority: Medium · Scope: Post · Done when: a number is recorded.
  > **Beginner how-to:** Open 10 tabs. Run `ps -o rss -p <pid>` to read memory in KB. Record it. Use `heaptrack` if you need detail.
- [ ] **P13.8 CPU profiling** — baseline during navigation. Deps: P3.3. Priority: Low · Scope: Post · Done when: a profile is recorded.
  > **Beginner how-to:** Run `perf record -g <command>` while navigating, then `perf report`. Save the report.
- [ ] **P13.9 Startup benchmark** — time to first frame. Deps: P3.1. Priority: High · Scope: MVP · Done when: a number is recorded and tracked.
  > **Beginner how-to:** Time from launch to the first visible frame. Do it 10 times and record the median.
- [ ] **P13.10 Tab performance** — 100 tabs open and switch. Deps: P3.8. Priority: Medium · Scope: Post · Done when: switch time is recorded.
  > **Beginner how-to:** Open 100 tabs and time switching between them. Record the average.
- [ ] **P13.11 Crash recovery test** — kill during use, then restore. Deps: P3.14. Priority: Critical · Scope: MVP · Done when: session restores after kill.
  > **Beginner how-to:** Use the P3.14 test in CI: kill the app, relaunch, check the tabs come back.
- [ ] **P13.12 Long-running stability** — 72 hours with 20 tabs. Deps: P3.8. Priority: High · Scope: Post · Done when: no crash and memory is bounded.
  > **Beginner how-to:** Post task. Start with 20 tabs and a script that navigates. Check memory (`ps -o rss`) every hour for 72 hours.

### PHASE 14 — Packaging and Distribution

- [ ] **P14.1 Build system (release)** — reproducible release builds. Deps: P2.10. Priority: High · Scope: MVP · Done when: two builds produce the same hash.
  > **Beginner how-to:** Run `cargo build --release`. Commit `Cargo.lock`. Build twice and compare `sha256sum` of the binary.
- [ ] **P14.2 Linux packaging** — generic Linux package. Deps: P14.1. Priority: Medium · Scope: Post · Done when: installs on one other distro.
  > **Beginner how-to:** Post task. Build an AppImage or tarball. Install it on one other distro and run it.
- [ ] **P14.3 Arch Linux package** — PKGBUILD. Deps: P2.12, P14.1. Priority: High · Scope: MVP · Done when: installs and removes cleanly on Arch.
  > **Beginner how-to:** Write a `PKGBUILD`. Build it in a clean chroot with `extra-x86_64-build`, then `sudo pacman -U <file>` to install.
- [ ] **P14.4 Installation and removal** — clean removal leaves no files. Deps: P14.3. Priority: High · Scope: MVP · Done when: a test shows no leftover files.
  > **Beginner how-to:** Run `sudo pacman -R carbon`, then check no files remain (`pacman -Ql carbon` before removal lists them).
- [ ] **P14.5 Updates** — update channel. Deps: P14.3. Priority: High · Scope: MVP · Done when: a newer version installs over an old one.
  > **Beginner how-to:** Bump the version to 0.1.1, build it, install over 0.1.0 with `pacman -U`, and run it.
- [ ] **P14.6 Rollbacks** — return to the previous version. Deps: P14.5. Priority: Medium · Scope: Post · Done when: rollback restores the prior version.
  > **Beginner how-to:** Post task. Keep the previous package file. Reinstall it with `pacman -U` and check the old version runs.
- [ ] **P14.7 Release channels and signing** — stable and test channels, signed releases. Deps: P14.5, P10.8. Priority: Critical · Scope: MVP · Done when: an unsigned release is refused.
  > **Beginner how-to:** Sign the package with `gpg --detach-sign`. Make the installer refuse a file with no valid signature. Test one unsigned file.
- [ ] **P14.8 Documentation** — install, use, configure, mod API. Deps: P1.11, P11.8. Priority: High · Scope: MVP · Done when: a new user installs from the docs alone.
  > **Beginner how-to:** Write an install page, a usage page and a mod API page. Ask someone who did not write them to install Carbon from them alone.
- [ ] **P14.9 First public release (M10)** — Deps: all MVP tasks. Priority: Critical · Scope: MVP · Done when: see M10.
  > **Beginner how-to:** When every MVP task is ticked and M9 is reached, tag the release with `git tag v0.1.0` and publish it.

### PHASE 15 — Post-MVP and Future

*Ideas only. Not scheduled. Each needs a Phase 0-style feasibility check before it is planned.*

- [ ] **P15.1 Additional operating systems** — Windows, macOS. Deps: P14.9. Scope: Post · Priority: High.
  > **Beginner how-to:** Ideas only. Before starting, write a one-page note in `docs/ideas/` covering the engine feature needed, the security risk and the maintenance cost.
- [ ] **P15.2 Additional browser engines** — only if feasible. Deps: P0.14. Scope: Future · Priority: Low.
  > **Beginner how-to:** Ideas only. Start with a one-page note in `docs/ideas/` covering feasibility first.
- [ ] **P15.3 Advanced mod development SDK** — Deps: P1.11. Scope: Post · Priority: Medium.
  > **Beginner how-to:** Ideas only. Start with a one-page note in `docs/ideas/` covering feasibility first.
- [ ] **P15.4 Community repository** — Deps: P8.11. Scope: Post · Priority: Medium.
  > **Beginner how-to:** Ideas only. Start with a one-page note in `docs/ideas/` covering feasibility first.
- [ ] **P15.5 Developer tools panel** — Deps: P6.6. Scope: Post · Priority: Low.
  > **Beginner how-to:** Ideas only. Start with a one-page note in `docs/ideas/` covering feasibility first.
- [ ] **P15.6 Advanced automation** — Deps: P1.8. Scope: Future · Priority: Low.
  > **Beginner how-to:** Ideas only. Start with a one-page note in `docs/ideas/` covering feasibility first.
- [ ] **P15.7 AI integrations** — each needs a privacy review first. Deps: P10.10. Scope: Future · Priority: Low.
  > **Beginner how-to:** Ideas only. Start with a privacy review note in `docs/ideas/` before anything else.
- [ ] **P15.8 Advanced workspace systems** — Deps: P4A.5. Scope: Future · Priority: Low.
  > **Beginner how-to:** Ideas only. Start with a one-page note in `docs/ideas/` covering feasibility first.
- [ ] **P15.9 Community themes and modules** — Deps: P8.6. Scope: Post · Priority: Low.
  > **Beginner how-to:** Ideas only. Start with a one-page note in `docs/ideas/` covering feasibility first.

---

## 3. Prioritized MVP checklist

The smallest realistic Carbon that can be built, tested and released. Everything tagged MVP above, in build order:

1. **Decisions first:** HK.1, P0.1, P0.2, P0.3, P0.8, P0.12, P0.14, P0.15, P0.13
2. **Architecture:** P1.1, P1.2, P1.4, P1.5, P1.7, P1.8, P1.12, P1.14
3. **Foundation:** P2.1, P2.2, P2.4, P2.10, P3.1–P3.8, P3.9–P3.14
4. **Layouts:** P4A.1–P4A.10, P4B.1–P4B.8, P4C.1–P4C.5
5. **Search:** P5.1–P5.4, P5.6, P5.9
6. **Core features:** P6.2–P6.6
7. **Modules (basic):** P7.1–P7.4, P7.6–P7.9, P7.11–P7.13, P1.11, P1.13
8. **Config and installer:** P9.2, P9.9, P9.10, P11.1–P11.8
9. **Security baseline:** P10.2, P10.3, P10.6, P10.7, P10.10
10. **Testing and release:** P13.1, P13.2, P13.4–P13.6, P13.9, P13.11, P14.1, P14.3–P14.5, P14.7, P14.8

Everything else (P5.5, P5.7, P5.8, P6.7–P6.13, P7.5, P7.10, P8.x, P9.1, P9.3–P9.8, P10.1, P10.4, P10.5, P10.8, P10.9, P12.x, P13.7, P13.8, P13.10, P13.12, P14.2, P14.6, P15.x) is **Post** or **Future**.

---

## 4. Dependency map

Arrows read "must come before". Do not start a task while any of its dependencies is open.

```
P0.1 ─▶ P0.2 (GATE: engine spike) ─▶ P0.4/P0.5/P0.6/P0.7 ─▶ P0.8 (GATE: licence) ─▶ P0.14 (GATE: engine)
                                                                                         │
P0.9 ─▶ P0.12 (GATE: first OS) ─▶ P0.13 (MVP scope)                                      ▼
P0.3 (closes Blitz-as-renderer question) ───────────────────────────────────────▶ P0.15 (GATE: UI host)
                                                                                         │
P0.15 + P1.1 ─▶ P1.3, P1.6, P1.8 ─▶ P1.7 (GATE: mod runtime) ─▶ P7.1–P7.4 ─▶ P7.8 ─▶ P8.6
P1.2 ─▶ P1.4 ─▶ P1.5 ─▶ P4A.1, P4B.1 ─▶ P4C.1 ─▶ P4C.2
P0.14 ─▶ P3.1 ─▶ P3.2 (M1: first website) ─▶ P3.3 ─▶ P3.4 ─▶ P3.5, P3.6, P5.1, P5.6
P3.2 ─▶ P3.7 ─▶ P3.8 ─▶ P3.9, P3.13 ─▶ P3.14 ─▶ P13.11
P1.10 ─▶ P3.9, P3.10, P3.11 ─▶ P4B.7, P5.7
P1.11 + P1.13 ─▶ P7.6 ─▶ P7.8 (install) ─▶ P7.9 ─▶ P8.6 ─▶ P8.12
P10.6 + P10.7 (permissions + sandbox) ─▶ P7.7 ─▶ P8.10 and any UNTRUSTED community mod
P2.5 ─▶ P10.4 (password storage) ─▶ P6.7 (password manager)
P14.3 ─▶ P14.5 ─▶ P14.7 ─▶ P14.9 (M10)
```

**Rules encoded in the map**

- Browser engine integration (P0.14, P3.1) must precede website rendering (P3.2).
- Browser state management (P3.8, P1.4) must precede reliable layout switching (P4C.1).
- Component APIs (P1.6) must precede component replacement mods (P7.3, P9.4).
- Mod manifests (P7.2) must precede marketplace installation (P8.6).
- Permission systems (P10.6, P7.7) must precede untrusted community mods (P8.6 used with third-party repos).

---

## 5. Milestones

| ID | Milestone | Completion criteria | Status |
|---|---|---|---|
| **M0** | Architecture defined | P0.12, P0.13, P0.14, P0.15 decided and recorded; P1.1, P1.4, P1.5, P1.7, P1.8, P1.12 written and reviewed | Not reached |
| **M1** | First website successfully rendered | P3.1 and P3.2 done: a real, non-trivial site renders in a Carbon window, with a kept screenshot, on the first OS from P0.12 | Not reached (blocked by P0.2, P0.14) |
| **M2** | Basic usable browser | P3.3–P3.14 done. The owner has used it as their daily browser for 7 consecutive days with no data loss | Not reached |
| **M3** | Vertical and horizontal layouts working | P4A.1–P4A.10 and P4B.1–P4B.8 done. P4C.1 and P4C.2 pass with 50 switches and no state loss | Not reached |
| **M4** | Search engine management working | P5.1–P5.4, P5.6, P5.9 done, including the 50-input URL detection test | Not reached |
| **M5** | First replaceable UI component | One slot from P1.6 (the tab system) can be replaced by a second implementation, selected in config, without rebuilding Core | Not reached (blocked by P1.7) |
| **M6** | First working mod | A test mod is installed, enabled, disabled and removed through P7.8–P7.9; it is refused when its API version is wrong; a crash disables it without taking Core down | Not reached |
| **M7** | Carbon Bonds prototype | A local repository with two modules is browsed, installed and removed from the Bonds screen | Not reached |
| **M8** | Carbon Config prototype | Theme, accent and layout change live from Config and persist (P9.2, P9.6, P9.7) | Not reached |
| **M9** | Stable MVP | Every MVP task in §3 is done. P13.1, P13.2, P13.4–P13.6, P13.11 pass in CI. A security review (P10.9) has no open critical findings | Not reached |
| **M10** | First public release | M9 reached. P14.3–P14.8 done. Signed release with install, update and removal tested on a clean Arch machine. Install docs reviewed by someone who did not write them | Not reached |

---

## 6. Major technical risks

| ID | Risk | Why it matters | Mitigation | Severity |
|---|---|---|---|---|
| **R1** | **The current stack cannot render websites.** weft and Blitz are HTML/CSS layout and paint, not a browser engine. Blitz is beta and passes 931 of 988 judged CSS cases and 904 of 1,000 HTML cases against headless Chrome, and it has no JavaScript. | Every website-facing task (P3.2 onward) depends on a real engine. This is the single largest risk. | P0.2 spike (GATE). Build chrome on weft only if P0.15 keeps it. | **Critical** |
| **R2** | Embedding and maintaining a Chromium or Gecko fork. | Fork upkeep grows with every engine release; it can take most of the team's time. | Prefer a supported embedding API (P0.4–P0.7). Record the fork cost in P0.14. | **Critical** |
| **R3** | **Compile-time UI vs runtime mods.** `weftc build` turns `frontend/` into Rust at build time, and views cannot be replaced at runtime. Carbon Modules and Config need UI replacement without a rebuild. | Decides whether the mod story works at all. Phases 7–9 depend on it. | GATE P1.7. Options: keep rebuild-based mods (simpler, weaker), add a runtime script or WASM host (flexible, more security surface), or hybrid. | **Critical** |
| **R4** | **weft platform limits.** No built-in async, no file dialogs, no app menus, no event object (no modifier keys or mouse position), no routing (screens cannot be tied to URLs), no persistence helpers, no `<select>`, no placeholder, IME untested. | Blocks downloads (P3.12), context menus (P4A.10), drag reorder, keyboard shortcuts, back-button-as-screen, and long work (history writes, network). | Track each limit in P0.11. Move work to threads with `on_tick`. Accept or work around each one before P4. | High |
| **R5** | Licensing and trademark. Redistributing a Chromium- or Firefox-based build needs notices, and the engine names are trademarked. Codec and DRM (e.g. Widevine) may have their own terms. | Can block distribution or force a rename. | P0.8 (GATE) with legal review where unclear. | High |
| **R6** | **Mods run with browser privileges.** A community mod that can change the UI or read pages can steal data. Sandboxing a mod that is also UI code may be hard. | Security incidents are costly and hard to undo. | P1.12 boundaries, P10.6 enforcement, P10.7 sandbox. Ship only official mods until P10.7 passes. | **Critical** |
| **R7** | Tested only on Linux Wayland. weft upstream lists X11, macOS and Windows as untested. | First-OS choice (P0.12) limits the first release. | Test on X11 as well. Keep Windows and macOS out of MVP. | Medium |
| **R8** | Scope: Core, UI, Modules, Bonds/Lab, Config, Sync and Installer are seven products. | Risk of never shipping. | Enforce §3 MVP cut. Build Config and Bonds as prototypes only (M7, M8). | High |
| **R9** | Search suggestions and engine APIs leak typed text to third parties, and some engines restrict automated use. | Privacy and legal risk. | P5.5 is Post. Check each engine's terms before adding suggestions. | Medium |
| **R10** | Installer scope creep: the prototype already asks 12 questions; the spec asks 4. | Slows MVP. | HK.5 and P11.x as the spec. | Medium |
| **R11** | Hard-coded local paths in `Cargo.toml`. | Builds are not reproducible. | HK.6, P2.10. | Medium |
| **R12** | Web expectations: sites that rely on DRM, codecs or extensions. | Users may see broken sites and blame Carbon. | Test set in P13.4. State the gaps in docs (P14.8). | Medium |

---

## 7. The five most logical first tasks

1. **HK.1 — Baseline commit.** Makes every later change reviewable. Needs your approval before committing.
2. **P0.2 — Engine spike.** Answers the largest unknown (R1) and gates M1, M0 and P3.
3. **P0.12 — Decide the first OS.** Recommendation: Linux (Arch first). Small, and it unblocks P2.12 and P0.13.
4. **P0.8 — Licence review for the engine candidates.** Can eliminate a candidate early, which saves spike time.
5. **P1.4 — Shared layout state model.** Derived from the existing `Tab` and `Workspace` structs in `frontend/index.rs`. It does not depend on the engine choice, and every layout task depends on it.

---

## 8. Scope decisions to confirm

These are recommendations, not decisions. Each needs your approval before the task it gates starts.

| Decision | Recommendation | Gate |
|---|---|---|
| First OS | Linux (Arch first) | P0.12 |
| Chrome toolkit | Keep weft/Blitz for the chrome only if the spike (P0.2) confirms the engine can be hosted next to it | P0.15 |
| Mod runtime | Start with rebuild-based modules (M5, M6); add a runtime host only after M6 | P1.7 |
| Installer | Four choices from the spec; move the rest to Post | HK.5 |
| Carbon Bonds / Config | Prototype only until M9 | M7, M8 |

---

## 9. Change log

| Date | Change | Reason |
|---|---|---|
| 2026-12-06 | Initial checklist created. All tasks unchecked. | Project baseline from the master checklist request. |
