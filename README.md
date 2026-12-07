<div align="center">

<br>

<h1>
  <code>C A R B O N</code>
</h1>

<h3>ONE FOUNDATION. INFINITE CONFIGURATIONS.</h3>

<p>
  A modular, highly configurable browser distribution.<br>
  Polished by default. Replaceable down to the last toolbar.
</p>

<p>
  <a href="#status">Status</a> ·
  <a href="#philosophy">Philosophy</a> ·
  <a href="#layouts">Layouts</a> ·
  <a href="#ecosystem">Ecosystem</a> ·
  <a href="#progress">Progress</a> ·
  <a href="#getting-started">Getting started</a> ·
  <a href="#roadmap">Roadmap</a>
</p>

<br>

</div>

> **Early development.** Carbon today is a visual prototype of its interface. It does not browse the web yet. See [Status](#status).

---

## <a id="status"></a>Status

```text
PROJECT STATUS
  Stage ............ Early development (visual prototype)
  Browser engine ... Not chosen (decision pending: see CHECKLIST.md, P0.14)
  Build ............ Currently failing (see Getting started)
  Overall progress . Not yet established
  Current milestone  M0: Architecture defined (not reached)
  Licence .......... Not yet selected
```

Overall progress is not calculated because no reliable percentage can be derived yet. The full task list lives in [`CHECKLIST.md`](CHECKLIST.md).

---

## Introduction

Carbon is an attempt to build a browser the way a good Linux distribution is built: one solid foundation, with every visible part open to change.

Most browsers decide how your tabs, toolbar and sidebar look and behave, then ask you to live with it. Carbon starts from the opposite end. It gives you a polished default, two native layouts and a clear set of replaceable components, so you can keep what works and swap out what does not.

Carbon is inspired by three things:

- **Arch Linux**: modularity, user ownership, transparency.
- **Zen Browser**: vertical tabs, workspaces, restrained design.
- **Modern developer tools**: precision, keyboard-driven work, customisation.

---

## <a id="philosophy"></a>Core philosophy

1. **Modularity.** Users can replace individual parts: the tab system, the address bar, the toolbar, the sidebar, the dashboard.
2. **User control.** Customisation is not artificially restricted.
3. **Minimalism.** A clean default experience that does not need configuring to be pleasant.
4. **Extensibility.** Room for community-made modules.
5. **Transparency.** Configuration is readable, and permissions are stated plainly.
6. **Flexibility.** One browser foundation, several possible experiences.

---

## <a id="layouts"></a>Two native layouts

Carbon has exactly two built-in layouts. They are two ways of arranging the same browser, not two editions.

|  | Vertical | Horizontal |
|---|---|---|
| Tabs | Vertical sidebar, collapsible and resizable | Conventional tab strip |
| Navigation | Compact controls in the sidebar | Full toolbar with address bar |
| Workspaces | Yes | Yes |
| Tab groups | Yes | Yes |
| Side panel | Part of the sidebar | Optional |

Both layouts are implemented as prototype screens in the repository. Neither is wired to a browser engine yet.

> **Screenshots:** none are committed to the repository yet. Captures of the prototype will be added here when they exist.

---

## <a id="ecosystem"></a>Modular ecosystem

Carbon is planned as six parts. Only the first is a code-level concern today; the rest are design targets.

| Component | Purpose | State |
|---|---|---|
| **Carbon Core** | The browser foundation | Planned |
| **Carbon Modules** | Individual replaceable components | Planned |
| **Carbon Bonds** | The mod ecosystem | Prototype screen only (sample data) |
| **Carbon Lab** | The mod marketplace | Planned |
| **Carbon Config** | Visual customisation studio | Prototype screen only (does not persist) |
| **Carbon Sync** | Synchronisation | Planned |

The goal: replace a tab system, a toolbar, an address bar, a sidebar or a dashboard independently, without forking the browser. How this will be enforced (runtime or rebuild-based, and how permissions work) is an open decision.

---

## Search engines

Search engines in Carbon are separate from the browser engine. The search engine answers "where do my queries go?"; the browser engine answers "how are pages drawn?".

Planned providers: Google, DuckDuckGo, Bing, Brave Search, Ecosia, Startpage, Kagi, and custom search engines.

The prototype has a search engine screen with these seven built-in providers and `!bang` shortcuts (for example `!k` for Kagi). It is not connected to real searches yet.

---

## <a id="progress"></a>Development progress

Status labels, applied from repository evidence only:

- **In Progress**: partly implemented and being worked on.
- **Prototype**: a visual or sample-data version exists; not functional.
- **Planned**: designed or listed, not started.
- **Not Verified**: status could not be confirmed.

### Foundation
- [ ] Product architecture: `Planned` (roadmap and checklist exist; no architecture document yet)
- [ ] Browser engine integration: `Planned` (engine not chosen; spike not run)
- [ ] Core browser functionality: `Planned`
- [ ] Persistent browser state: `Planned`
- [ ] Configuration system: `Planned`

### Browser Experience
- [ ] Vertical layout: `Prototype`
- [ ] Horizontal layout: `Prototype`
- [ ] Tab management: `Prototype`
- [ ] Workspace management: `Prototype`
- [ ] Address and navigation system: `Prototype`
- [ ] Search engine management: `Prototype`
- [ ] Appearance customisation: `Prototype`

### Core Features
- [ ] Bookmarks and history: `Prototype` (sample data)
- [ ] Downloads: `Prototype` (sample data)
- [ ] Password management: `Planned`
- [ ] Extensions: `Planned`
- [ ] Privacy and security: `Planned`
- [ ] Developer tools: `Planned`

### Modularity
- [ ] Component architecture: `Planned`
- [ ] Mod API: `Planned`
- [ ] Mod installation and management: `Planned`
- [ ] Component replacement: `Planned`
- [ ] Module permissions and security: `Planned`

### Ecosystem
- [ ] Carbon Bonds: `Prototype` (screen only, nothing is downloaded)
- [ ] Carbon Lab: `Planned`
- [ ] Carbon Config: `Prototype` (screen only, does not persist)
- [ ] Carbon Sync: `Planned`
- [ ] Community mod support: `Planned`

### Release
- [ ] Installer: `Prototype` (setup wizard screens, not wired to install anything)
- [ ] Packaging: `Planned`
- [ ] Testing and optimisation: `Not Verified` (no test suite in the repository)
- [ ] Documentation: `In Progress` (this README and the checklist files)
- [ ] First stable release: `Planned`

The detailed task list, with owners, dependencies and completion criteria, is in [`CHECKLIST.md`](CHECKLIST.md).

---

## Technology stack

**Implemented in this repository**

- **Rust** (edition 2024): the application crate (`carbon`), see `Cargo.toml`.
- **weft**: a Rust framework that turns HTML, CSS and Rust into a native window. Used through a local path dependency to `/home/hrmn/Projects/html_to_rust`, which is not portable yet (tracked as HK.6).
- **Blitz**: the HTML and CSS rendering engine that weft uses. It is a layout and paint engine, not a web browser engine, and has no JavaScript.
- **HTML and CSS**: the user interface (`frontend/`).
- **Google Fonts** (Geist, Inter, JetBrains Mono): loaded by `frontend/index.html`.

**Planned, not yet chosen**

- **Browser engine**: candidates are CEF (Chromium), WebKitGTK, Servo and others, to be decided in P0.14.
- **Mod runtime**: rebuild-based, runtime script, or WASM, to be decided in P1.7.
- **Storage, networking, installer, packaging**: see the stack entries in [`CHECKLIST.md`](CHECKLIST.md).

Carbon is not planned to be written entirely in Rust. The language for each component will be recorded per component (P2.3).

---

## Roadmap

1. **Research and architecture**: engine and UI-host decisions, architecture documents.
2. **Browser foundation**: a real page rendered in a Carbon window, navigation, tabs, profiles.
3. **Native layouts**: vertical and horizontal, sharing one state model.
4. **Core browser features**: bookmarks, history, downloads, privacy, permissions.
5. **Modular component system**: component contracts, mod API, permissions.
6. **Carbon Bonds ecosystem**: repository format, install, update, signing.
7. **Carbon Config**: visual configuration with live preview.
8. **Testing and optimisation**: unit, integration, compatibility and security tests.
9. **Public release**: installer and Arch Linux packaging first.

Milestones M0 to M10 and their criteria are in [`CHECKLIST.md`](CHECKLIST.md#5-milestones). None has been reached yet.

---

## Repository structure

```text
carbon/
├── Cargo.toml            crate settings; weft and Blitz dependencies
├── Cargo.lock
├── README.md             this file
├── CHECKLIST.md          master development checklist (source of truth)
├── CHECKLIST-GUIDE.md    how to complete each task
├── BEGINNER-GUIDE.md     introduction to the tools and workflow
├── frontend/             the interface: edit these
│   ├── index.html        window shell
│   ├── index.rs          all logic and sample data
│   ├── style.css         all styling
│   ├── views/            one file per screen
│   ├── components/       reusable icon components
│   └── assets/logo.svg   logo file
├── src/                  generated by weftc from frontend/; do not edit
│   ├── main.rs
│   ├── index.html
│   ├── base.css
│   └── app.css
└── claude_design_files/
    └── carbon-design.zip design mockups (archive)
```

---

## <a id="getting-started"></a>Getting started

Carbon does not run yet. The build fails after the HK.4 rename: `frontend/index.rs` still refers to the old `engine` field in about ten places, which the generated `src/main.rs` then inherits. This is a known, tracked issue.

What is verified:

```bash
weftc build      # compiles frontend/ into src/main.rs
```

This requires the `weftc` compiler from the `html_to_rust` checkout, and that checkout must sit at the path given in `Cargo.toml`.

After `weftc build`, `cargo check` reports 10 errors, all `no field engine` or `no field engine_name` on `Workspace`. Once those are fixed, the intended run command is:

```bash
cargo run       # opens the prototype window
```

Neither `cargo check` nor `cargo run` has been confirmed to succeed in this state.

Editing guide:

- `frontend/index.rs`: logic and data. Start at its header and section map.
- `frontend/views/*.html`: one file per screen.
- `frontend/style.css`: styling, themed by CSS variables.
- `src/`: never edit by hand. Run `weftc build` instead.

---

## Contributing

Carbon is at the stage where the direction is still being set. A formal contribution workflow has not been established.

- **Bug reports:** a clear description, steps to reproduce, and the output of `cargo check`. Please wait for the build to be fixed first, since most failures are currently known.
- **Feature proposals:** open an issue describing the problem first. Check [`CHECKLIST.md`](CHECKLIST.md) to see whether it is already planned.
- **Code contributions:** not yet open. Each change should reference a task ID from the checklist.
- **Documentation:** welcome. Keep claims to what the repository shows.
- **Community modules:** not yet possible. The mod API and permission model are still being designed.

---

## License

No license has been selected yet, so the repository does not grant any reuse rights. A license will be chosen before any public release.

---

<div align="center">

<br>

**A browser should be a foundation, not a limitation.**

<br>

`Project Carbon  ·  One Foundation. Infinite Configurations.`

<br>

</div>
