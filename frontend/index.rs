//! ============================================================================================
//!  CARBON: all app logic lives in this one file.
//! ============================================================================================
//!
//!  HOW THE PIECES FIT TOGETHER
//!  ---------------------------
//!    frontend/index.html        the window. It only picks which screen (views) to show.
//!    frontend/views/*.html      one file per screen: browser, setup, bonds, search, and the
//!                               three config-* parts (Config wraps the live browser preview).
//!    frontend/components/*.html tiny reusable pieces (the two icon components).
//!    frontend/style.css         all the styling, in sections, with CSS variables for the theme.
//!    frontend/index.rs          THIS FILE: the data (State) and the functions the pages call.
//!
//!  THE THREE RULES OF WEFT (read these once, then the rest is easy)
//!  ----------------------------------------------------------------
//!    1. A page shows data with `{field}`. The field is a `pub` field of `State`, or a
//!       `pub fn name(&self)` method that takes no arguments.
//!    2. A page reacts to the user with `onclick="do_something(arg)"`. `do_something` must be a
//!       `pub fn` of `impl State` that takes `&mut self` (plus the arguments you pass).
//!    3. After a handler runs, the page redraws itself from the new State. You never touch the
//!       page from Rust.
//!
//!  GOOD TO KNOW
//!  ------------
//!    * weftc reads THIS file as text, so every struct the pages use and every handler must be
//!      written here (not in a `mod`). After editing run `weftc build`, then `cargo run`.
//!    * Text inputs use `w-model="field"`. They change the field directly and do NOT call any
//!      of our code, so anything that depends on what was typed must be a method (read live),
//!      not something we store. Example: `suggestions()` below.
//!    * The pages cannot do math or call methods with arguments, so anything "computed" is a
//!      field we keep up to date in `refresh()`, or a no-argument method.
//!    * Everything shown (tabs, pages, search results, modules) is SAMPLE DATA.
//!
//!  MAP OF THIS FILE (search for the banner text)
//!  ---------------------------------------------
//!    1. ICONS AND SAMPLE DATA          constants
//!    2. DATA TYPES                     structs, grouped by screen
//!    3. STATE                          every field the pages can read
//!    4. STARTING VALUES                `Default`: what the app looks like when it opens
//!    5. SHARED: refresh, themes, screens
//!    6. BROWSER                        tabs, workspaces, address bar, menus
//!    7. SEARCH ENGINES                 the Search engines screen
//!    8. CONFIG                         the Carbon Config screen
//!    9. BONDS                          the Carbon Bonds (module store) screen
//!   10. SETUP                          the first-run Initial setup wizard
//!   11. SMALL HELPERS

// ============================================================================================
// 1. ICONS AND SAMPLE DATA
// ============================================================================================

// Icons are SVG path strings (24x24 grid). A page draws one with
// `<x-icon d="..."></x-icon>`, where `d` is one of these strings.
const IC_SEARCH: &str = "M11 4a7 7 0 1 0 0 14 7 7 0 0 0 0-14zM20.5 20.5l-4.6-4.6";
const IC_TAB: &str = "M3.5 6h17v12h-17zM3.5 10h17";
const IC_BRIEFCASE: &str = "M3.5 8h17v11.5h-17zM9 8V5h6v3M3.5 13h17";
const IC_FLASK: &str = "M9.5 3.5h5M10.5 3.5v6L5 18.5a1.8 1.8 0 0 0 1.6 2.8h10.8a1.8 1.8 0 0 0 1.6-2.8l-5.5-9v-6";
const IC_HOME: &str = "M4 11l8-7 8 7v9.5h-5.5V14h-5v6.5H4z";
const IC_BOOKMARK: &str = "M7 4h10v16l-5-3.5L7 20z";
const IC_HISTORY: &str = "M3.5 12a8.5 8.5 0 1 0 2.6-6.1L3.5 8.5M3.5 3.5v5h5M12 8v4.5l3 1.8";
const IC_DL: &str = "M12 4v11M7.5 11L12 15.5 16.5 11M5 20h14";
const IC_BLOCKS: &str = "M4 4h7v7H4zM13 4h7v7h-7zM4 13h7v7H4zM15.5 13v7M13 16.5h7";

// Search engines the app starts with: (id, name, shortcut, URL template). `%s` = the query.
// Typing the shortcut first (`!k cats`) searches with that engine just once.
const BUILTIN_ENGINES: [(&str, &str, &str, &str); 7] = [
    ("google", "Google", "!g", "https://www.google.com/search?q=%s"),
    ("ddg", "DuckDuckGo", "!ddg", "https://duckduckgo.com/?q=%s"),
    ("bing", "Bing", "!b", "https://www.bing.com/search?q=%s"),
    ("brave", "Brave Search", "!br", "https://search.brave.com/search?q=%s"),
    ("ecosia", "Ecosia", "!e", "https://www.ecosia.org/search?q=%s"),
    ("startpage", "Startpage", "!sp", "https://www.startpage.com/do/search?q=%s"),
    ("kagi", "Kagi", "!k", "https://kagi.com/search?q=%s"),
];

// Rows of the side panel (bookmarks, history, downloads, extensions): (left text, right text).
const BOOKMARKS: [(&str, &str); 5] = [
    ("Carbon docs", "carbon.example"),
    ("Roadmap", "plan.example"),
    ("Bonds", "bonds.example"),
    ("Shortcuts", "carbon.example/keys"),
    ("Releases", "carbon.example/release"),
];
const HISTORY: [(&str, &str); 5] = [
    ("Config reference", "09:12"),
    ("Issue 482", "09:05"),
    ("Build status", "08:51"),
    ("Tiling window managers", "Yesterday"),
    ("Sidebar patterns", "Yesterday"),
];
const DOWNLOADS: [(&str, &str); 2] = [("carbon-0.9.0.tar.zst", "42%"), ("theme-pack.carbonbond", "Done")];
const EXTENSIONS: [(&str, &str); 3] = [("Page notes", "On"), ("Reading list", "On"), ("Link checker", "Off")];

// ============================================================================================
// 2. DATA TYPES  (one struct per kind of thing a page loops over with `w-for`)
// ============================================================================================

// ---------- Browser ----------

/// One browser tab. The page loops over lists of these to draw the sidebar / tab strip.
pub struct Tab {
    pub id: usize,        // unique number; handlers get this to know which tab was clicked
    pub ws: String,       // workspace this tab belongs to: "work" | "research" | "home"
    pub title: String,    // text in the sidebar
    pub fav: String,      // one letter standing in for the site icon
    pub host: String,     // "carbon.example"
    pub path: String,     // "/docs/config"
    pub page: String,     // which sample page to show: article | docs | repo | results | newtab | err
    pub pinned: bool,     // shown in the 3-column grid at the top
    pub group: String,    // group name ("" = not in a group)
    pub dim: bool,        // looks faded (sleeping tab)
    pub loading: bool,    // favicon looks pale
    pub error: bool,      // red favicon
    pub active: bool,     // the tab being viewed (kept up to date by refresh())
    pub pre: String,      // tree-tabs drawing characters ("├─" / "└─"), "" when tree tabs are off
}

/// A workspace is a separate set of tabs with its own icon, colour and (optionally) search engine.
pub struct Workspace {
    pub id: String,
    pub name: String,
    pub icon: String,         // SVG path
    pub color: String,        // "#E6D5B3"
    pub search_engine: String,       // engine id, or "" meaning "use the default engine"
    pub search_engine_name: String,  // the engine really used, e.g. "DuckDuckGo" (set by refresh)
    pub engine_label: String, // like engine_name, but "Default · DuckDuckGo" when not chosen
    pub tabs: usize,          // how many tabs it holds (set by refresh)
    pub current: bool,        // is this the workspace being viewed (set by refresh)
}

/// One row under the address bar while typing.
pub struct Suggestion {
    pub label: String,
    pub hint: String, // small grey text on the right
    pub icon: String, // SVG path
    pub focus: bool,  // highlighted first row
}

/// One row of the main menu. `rule: true` means "draw a divider line here".
pub struct MenuItem {
    pub key: String, // what menu_action() receives
    pub label: String,
    pub hint: String, // shortcut text on the right
    pub rule: bool,
}

/// Generic two-text row (bookmarks, history...). `letter` is the first letter, used as an icon.
pub struct Row {
    pub a: String,
    pub b: String,
    pub letter: String,
}

/// One icon button in the side panel header (bookmarks / history / downloads / extensions).
pub struct PanelTab {
    pub key: String,
    pub name: String,
    pub icon: String,
    pub current: bool,
}

/// The small `!g` `!ddg`... buttons under the address bar.
pub struct Chip {
    pub key: String,   // engine id
    pub short: String, // "!ddg"
    pub current: bool,
}

// ---------- Search engines screen ----------

/// A search engine. The Search screen edits `kw` and `url` directly with text boxes.
pub struct Engine {
    pub id: String,
    pub name: String,
    pub kw: String,  // shortcut, e.g. "!ddg"
    pub url: String, // template with %s
    pub builtin: bool,
    pub tag: String,        // "Built-in" or "Custom" (set by refresh)
    pub is_default: bool,   // the default engine (set by refresh)
}

/// One line of the "Per workspace" box.
pub struct WsEngineRow {
    pub id: String,
    pub name: String,
    pub engine: String, // label shown on the button
}

// ---------- Config screen ----------

/// A line in the "Component hierarchy" list on the left of Config.
pub struct ConfigNode {
    pub key: String,
    pub name: String,
    pub state: String, // small text on the right: "Built-in", "Bonds · official"...
    pub current: bool,
}

/// One choice for the selected slot (for example "Tree tabs" for the Tab system).
pub struct ConfigOption {
    pub value: String,
    pub name: String,
    pub src: String,
    pub desc: String,
    pub current: bool,
}

/// One accent colour dot.
pub struct Swatch {
    pub name: String,
    pub color: String, // what the dot shows
    pub current: bool,
}

// ---------- Bonds screen (module store) ----------

/// A small named value shown in a module's "Configuration" box.
pub struct ModOpt {
    pub name: String,
    pub value: String,
}

/// A module you can install from Carbon Bonds. `installed` and `has_update` change at runtime.
pub struct Module {
    pub id: String,
    pub name: String,
    pub slot: String, // which part of the browser it replaces: Tabs, Navigation...
    pub tier: String, // Official | Community | Experimental
    pub cat: String,  // category in the left list
    pub ver: String,
    pub new_ver: String, // version of the available update ("" = none ever)
    pub desc: String,
    pub perms: String,
    pub deps: String,
    pub conf: String, // what it conflicts with
    pub compat: String,
    pub options: Vec<ModOpt>,
    pub installed: bool,
    pub has_update: bool,
}

/// A card in the module grid (and the Featured banner).
pub struct ModuleCard {
    pub id: String,
    pub name: String,
    pub slot: String,
    pub tier: String,
    pub desc: String,
    pub state: String, // "Installed" | "Update available" | "Not installed"
    pub installed: bool,
    pub current: bool, // the card whose details are open
}

/// Everything the right-hand details panel shows.
pub struct ModuleDetail {
    pub id: String,
    pub name: String,
    pub slot: String,
    pub tier: String,
    pub desc: String,
    pub version: String, // "1.1.0 → 1.2.0 available"
    pub compat: String,
    pub perms: String,
    pub deps: String,
    pub conf: String,
    pub options: Vec<ModOpt>,
    pub installed: bool,
    pub can_update: bool,
    pub can_install: bool,
    pub install_label: String, // "Install" or "Replace Tree tabs"
    pub warn: bool,
    pub warn_text: String,
}

/// A button in the left list of Bonds (views, categories) or the tier filter row.
pub struct Filter {
    pub name: String,
    pub count: String, // right-aligned number, "" when not used
    pub current: bool,
}

// ---------- Setup wizard ----------

/// A big choice card: mode, layout, browser engine.
pub struct Choice {
    pub value: String,
    pub name: String,
    pub desc: String,
    pub selected: bool,
}

/// A row of small option buttons ("Theme: light dark system").
pub struct OptionRow {
    pub key: String, // passed back to setup_choose()
    pub name: String,
    pub options: Vec<OptionButton>,
}
pub struct OptionButton {
    pub name: String,
    pub selected: bool,
}

/// One provider you can choose for a core component (e.g. "System keyring" for passwords).
pub struct SetupProvider {
    pub name: String,
    pub tag: String, // "Built-in", "Third party"...
    pub desc: String,
    pub rec: String, // "Recommended" for the first one
    pub chosen: bool,
}

/// A core component row in the "Core components" step.
pub struct SetupComp {
    pub id: String,
    pub name: String,
    pub desc: String,
    pub optional: bool,        // optional ones have an On/Off switch
    pub on: bool,
    pub pick: String,          // chosen provider name ("" = none yet)
    pub open: bool,            // the row is expanded
    pub adding: bool,          // the "add other option" form is open for this row
    pub providers: Vec<SetupProvider>,
    pub custom: Vec<SetupProvider>, // providers added by the user, appended to `providers` by refresh
    pub status: String,        // "Off", "Choose a provider" or the provider name (set by refresh)
    pub status_set: bool,      // true when a provider is chosen (set by refresh)
    pub button: String,        // "Choose" | "Change" | "Close" (set by refresh)
}

/// A starter mod you can tick in the wizard.
pub struct SetupMod {
    pub id: String,
    pub name: String,
    pub cat: String,
    pub desc: String,
    pub perm: String,
    pub warn: bool, // permission text drawn in yellow
    pub selected: bool,
}

/// A "Mode: Simple" line in the review step.
pub struct SummaryRow {
    pub k: String,
    pub v: String,
}

/// A progress dot at the top of the wizard.
pub struct Dot {
    pub done: bool,
}

// ============================================================================================
// 3. STATE  (everything the pages can read; grouped by what it belongs to)
// ============================================================================================

pub struct State {
    // ---------- which screen is showing ----------
    /// "browser" | "setup" | "config" | "bonds" | "search". index.html shows views/<screen>.html.
    pub screen: String,

    // ---------- look (shared by every screen) ----------
    pub theme: String,       // "dark" | "light"
    pub layout: String,      // "vertical" | "horizontal"
    pub accent: String,      // "" (theme colour) or "#9EC5B0"...
    pub font_size: i32,      // 12..16, the base text size in px
    pub radius: i32,         // 0..20, corner roundness slider (controls use half of it)
    pub animations: bool,    // saved in the config JSON. (Weft has no animations yet, so no effect.)

    // ---------- "mods": swappable parts of the browser (set in Config) ----------
    pub mod_nav: String,     // "default" | "terminal"   address bar style
    pub mod_tabs: String,    // "default" | "tree"       tab list style
    pub mod_toolbar: String, // "default" | "minimal"    horizontal-layout toolbar
    pub mod_dash: String,    // "default" | "widgets"    new-tab page
    pub mod_status: String,  // "off" | "monitor"        bottom status bar

    // ---------- browser: sidebar ----------
    pub sidebar_open: bool,
    pub sidebar_width: usize, // 0, 1, 2 -> 220, 264, 320 px

    // ---------- browser: tabs and workspaces ----------
    pub all_tabs: Vec<Tab>,   // every tab of every workspace (the source of truth)
    pub next_id: usize,       // id for the next tab we create
    pub active_id: usize,     // id of the tab being viewed
    pub workspaces: Vec<Workspace>,
    pub ws: String,           // id of the current workspace

    // ---------- browser: what the current tab shows (set by refresh) ----------
    pub cur_title: String,
    pub cur_host: String,
    pub cur_path: String,
    pub page: String,
    pub results_query: String,
    pub results_engine: String,

    // ---------- browser: lists derived from all_tabs (set by refresh) ----------
    pub ws_tabs: Vec<Tab>,     // tabs of the current workspace
    pub pinned: Vec<Tab>,      // ...that are pinned
    pub group_tabs: Vec<Tab>,  // ...that are in a group
    pub rest_tabs: Vec<Tab>,   // ...everything else
    pub has_group: bool,
    pub group_name: String,    // "Release 0.9"
    pub group_label: String,   // what the header shows ("~/release-0.9" with tree tabs)
    pub tab_count: usize,
    pub ws_name: String,       // current workspace name / icon / colour
    pub ws_icon: String,
    pub ws_color: String,

    // ---------- browser: side panel, menus, small lists (set by refresh) ----------
    pub bookmarks: Vec<Row>,
    pub panel_tabs: Vec<PanelTab>,
    pub panel_title: String,
    pub panel_rows: Vec<Row>,
    pub menu_items: Vec<MenuItem>,

    // ---------- browser: overlays and toggles ----------
    pub menu_open: bool,
    pub omni_open: bool,     // the address / command bar is open
    pub new_mode: bool,      // ...and it will open a NEW tab
    pub q: String,           // text typed in the address bar (text box writes here directly)
    pub ws_manager: bool,
    pub palette: bool,
    pub panel_open: bool,
    pub panel_tab: String,   // "bookmarks" | "history" | "downloads" | "ext"
    pub split: bool,
    pub reader: bool,
    pub pip: bool,
    pub loading: bool,

    // ---------- search engines ----------
    pub engines: Vec<Engine>,
    pub default_engine: String, // engine id used by workspaces that did not choose one
    pub new_name: String,       // the "Add a search engine" form
    pub new_kw: String,
    pub new_url: String,
    pub new_msg: String,
    pub new_ok: bool,           // message colour: green when true, red when false

    // ---------- config screen ----------
    pub config_sel: String,     // which slot is selected on the left
    pub config_edit: String,    // text of the "Configuration" JSON box (editable)
    pub config_msg: String,     // result of the last Apply

    // ---------- bonds screen ----------
    pub modules: Vec<Module>,
    pub bonds_view: String,     // "Discover" | "Installed" | "Updates"
    pub bonds_cat: String,      // "All" or a category
    pub bonds_tier: String,     // "All" | "Official" | "Community" | "Experimental"
    pub bonds_query: String,    // search box (written directly by the text box)
    pub bonds_sel: String,      // id of the module whose details are open
    pub bonds_note: String,     // grey message at the bottom of the details panel

    // ---------- setup wizard ----------
    pub setup_step: usize,      // index into setup_steps()
    pub setup_mode: String,     // "Simple" | "Advanced" | "Tinkerer" | "NERD"
    pub setup_backend: String,  // "gecko" | "chromium"
    pub setup_theme: String,    // "light" | "dark" | "system"
    pub setup_accent: String,   // "cream" | "sage" | "clay"
    pub setup_density: String,  // "Compact" | "Normal" | "Roomy"
    pub setup_track: String,    // privacy answers
    pub setup_cookies: String,
    pub setup_https: String,
    pub setup_proxy: String,    // network answers
    pub setup_doh: String,
    pub proxy_host: String,     // text boxes
    pub doh_url: String,
    pub setup_comps: Vec<SetupComp>,
    pub add_name: String,       // the "add other option" form of a component
    pub add_url: String,
    pub add_msg: String,
    pub setup_mods: Vec<SetupMod>,
    pub installing: bool,       // the fake install is running
    pub install_pct: usize,     // 0..100
    pub install_ticks: usize,   // counts on_tick calls between progress steps
}

// ============================================================================================
// 4. STARTING VALUES  (what the app looks like the moment it opens)
// ============================================================================================

impl Default for State {
    fn default() -> Self {
        let mut s = State {
            screen: "browser".into(),

            theme: "dark".into(),
            layout: "vertical".into(),
            accent: String::new(),
            font_size: 13,
            radius: 12,
            animations: true,

            mod_nav: "default".into(),
            mod_tabs: "default".into(),
            mod_toolbar: "default".into(),
            mod_dash: "default".into(),
            mod_status: "off".into(),

            sidebar_open: true,
            sidebar_width: 1,

            all_tabs: sample_tabs(),
            next_id: 100,
            active_id: 4, // "Module contracts"
            workspaces: vec![
                workspace("work", "Work", IC_BRIEFCASE, "#E6D5B3", ""),
                workspace("research", "Research", IC_FLASK, "#9EC5B0", "kagi"),
                workspace("home", "Personal", IC_HOME, "#D9A98B", ""),
            ],
            ws: "work".into(),

            cur_title: String::new(),
            cur_host: String::new(),
            cur_path: String::new(),
            page: "article".into(),
            results_query: String::new(),
            results_engine: String::new(),

            ws_tabs: Vec::new(),
            pinned: Vec::new(),
            group_tabs: Vec::new(),
            rest_tabs: Vec::new(),
            has_group: false,
            group_name: String::new(),
            group_label: String::new(),
            tab_count: 0,
            ws_name: String::new(),
            ws_icon: String::new(),
            ws_color: String::new(),

            bookmarks: Vec::new(),
            panel_tabs: Vec::new(),
            panel_title: String::new(),
            panel_rows: Vec::new(),
            menu_items: Vec::new(),

            menu_open: false,
            omni_open: false,
            new_mode: false,
            q: String::new(),
            ws_manager: false,
            palette: false,
            panel_open: false,
            panel_tab: "bookmarks".into(),
            split: false,
            reader: false,
            pip: false,
            loading: false,

            engines: BUILTIN_ENGINES
                .iter()
                .map(|(id, name, kw, url)| Engine {
                    id: (*id).into(),
                    name: (*name).into(),
                    kw: (*kw).into(),
                    url: (*url).into(),
                    builtin: true,
                    tag: String::new(),
                    is_default: false,
                })
                .collect(),
            default_engine: "ddg".into(),
            new_name: String::new(),
            new_kw: String::new(),
            new_url: String::new(),
            new_msg: String::new(),
            new_ok: true,

            config_sel: "tabs".into(),
            config_edit: String::new(),
            config_msg: String::new(),

            modules: sample_modules(),
            bonds_view: "Discover".into(),
            bonds_cat: "All".into(),
            bonds_tier: "All".into(),
            bonds_query: String::new(),
            bonds_sel: "tree".into(),
            bonds_note: String::new(),

            setup_step: 0,
            setup_mode: "Simple".into(),
            setup_backend: "gecko".into(),
            setup_theme: "dark".into(),
            setup_accent: "cream".into(),
            setup_density: "Normal".into(),
            setup_track: "Standard".into(),
            setup_cookies: "Block third-party".into(),
            setup_https: "On".into(),
            setup_proxy: "System".into(),
            setup_doh: "Off".into(),
            proxy_host: String::new(),
            doh_url: String::new(),
            setup_comps: sample_setup_comps(),
            add_name: String::new(),
            add_url: String::new(),
            add_msg: String::new(),
            setup_mods: sample_setup_mods(),
            installing: false,
            install_pct: 0,
            install_ticks: 0,
        };
        s.refresh();
        s
    }
}

/// Builds one workspace with the counters left empty (refresh fills them in).
fn workspace(id: &str, name: &str, icon: &str, color: &str, engine: &str) -> Workspace {
    Workspace {
        id: id.into(),
        name: name.into(),
        icon: icon.into(),
        color: color.into(),
        search_engine: engine.into(),
        search_engine_name: String::new(),
        engine_label: String::new(),
        tabs: 0,
        current: false,
    }
}

/// Builds one plain tab. The sample list below then flips on `pinned`, `group`... where needed.
fn tab(id: usize, ws: &str, title: &str, fav: &str, host: &str, path: &str, page: &str) -> Tab {
    Tab {
        id,
        ws: ws.into(),
        title: title.into(),
        fav: fav.into(),
        host: host.into(),
        path: path.into(),
        page: page.into(),
        pinned: false,
        group: String::new(),
        dim: false,
        loading: false,
        error: false,
        active: false,
        pre: String::new(),
    }
}

/// The 15 sample tabs from the design (8 in Work, 4 in Research, 3 in Personal).
fn sample_tabs() -> Vec<Tab> {
    let mut t = Vec::new();

    // ----- Work -----
    let mut a = tab(1, "work", "Pull requests", "C", "carbon.example", "/core/pulls", "repo");
    a.pinned = true;
    t.push(a);
    let mut a = tab(2, "work", "Roadmap", "R", "plan.example", "/roadmap", "docs");
    a.pinned = true;
    t.push(a);
    let mut a = tab(3, "work", "Mail", "M", "mail.example", "/inbox", "docs");
    a.pinned = true;
    t.push(a);
    // three tabs in the group "Release 0.9"
    let mut a = tab(4, "work", "Module contracts", "M", "carbon.example", "/docs/module-contracts", "docs");
    a.group = "Release 0.9".into();
    t.push(a);
    let mut a = tab(5, "work", "Config reference", "D", "carbon.example", "/docs/config", "docs");
    a.group = "Release 0.9".into();
    a.dim = true; // faded: pretend it is sleeping
    t.push(a);
    let mut a = tab(6, "work", "Issue 482: tab tree restore", "I", "carbon.example", "/core/issues/482", "repo");
    a.group = "Release 0.9".into();
    a.loading = true;
    t.push(a);
    t.push(tab(7, "work", "On quiet interfaces", "N", "notes.example", "/quiet-interfaces", "article"));
    let mut a = tab(8, "work", "Build status", "S", "ci.example", "/builds", "err");
    a.error = true;
    t.push(a);

    // ----- Research -----
    let mut a = tab(11, "research", "Tiling window managers", "T", "papers.example", "/tiling", "article");
    a.pinned = true;
    t.push(a);
    t.push(tab(12, "research", "Sidebar patterns", "S", "ux.example", "/sidebars", "article"));
    t.push(tab(13, "research", "Keyboard-first interfaces", "K", "ux.example", "/keyboard", "article"));
    t.push(tab(14, "research", "Tree-style tabs, ten years on", "T", "ux.example", "/tree-tabs", "article"));

    // ----- Personal -----
    let mut a = tab(21, "home", "Weeknight recipes", "R", "cook.example", "/weeknight", "article");
    a.pinned = true;
    t.push(a);
    t.push(tab(22, "home", "Train times", "T", "rail.example", "/times", "docs"));
    t.push(tab(23, "home", "Reading list", "L", "read.example", "/list", "article"));
    t
}

/// Builds one Bonds module from short text (keeps the sample list below readable).
#[allow(clippy::too_many_arguments)]
fn module(
    id: &str, name: &str, slot: &str, tier: &str, cat: &str, ver: &str, desc: &str,
    perms: &str, deps: &str, conf: &str, compat: &str, options: &[(&str, &str)],
) -> Module {
    Module {
        id: id.into(),
        name: name.into(),
        slot: slot.into(),
        tier: tier.into(),
        cat: cat.into(),
        ver: ver.into(),
        new_ver: String::new(),
        desc: desc.into(),
        perms: perms.into(),
        deps: deps.into(),
        conf: conf.into(),
        compat: compat.into(),
        options: options.iter().map(|(n, v)| ModOpt { name: (*n).into(), value: (*v).into() }).collect(),
        installed: false,
        has_update: false,
    }
}

/// The 8 sample modules of Carbon Bonds. "Widget dashboard" and "Resource monitor" start installed.
fn sample_modules() -> Vec<Module> {
    let mut m = vec![
        module("tree", "Tree tabs", "Tabs", "Official", "Tabs", "1.0.0", "Show tab groups as an indented tree.",
            "Read tab titles and relations", "None", "Graph tabs", "Carbon 0.9+ (sample)",
            &[("Show guides", "On"), ("Indent", "16 px")]),
        module("term", "Terminal navigation", "Navigation", "Official", "Navigation", "1.0.0", "Prompt-style address bar with monospace type.",
            "Read current URL", "None", "Other address bars", "Carbon 0.9+ (sample)", &[("Prompt symbol", ">")]),
        module("mintb", "Minimal toolbar", "Toolbar", "Official", "Toolbar", "1.0.0", "Keeps only downloads and the menu.",
            "None", "None", "Other toolbars", "Carbon 0.9+ (sample)", &[("Show downloads", "On")]),
        module("wid", "Widget dashboard", "Dashboard", "Official", "Dashboards", "1.1.0", "A new tab page made of widgets.",
            "Read bookmarks", "None", "Other dashboards", "Carbon 0.9+ (sample)", &[("Columns", "4")]),
        module("mon", "Resource monitor", "Status", "Official", "Monitors", "1.0.0", "Network, memory, CPU and download progress.",
            "Read system usage", "None", "None", "Carbon 0.9+ (sample)", &[("Refresh", "2 s")]),
        module("graph", "Graph tabs", "Tabs", "Experimental", "Tabs", "0.2.0", "Navigate tabs as a graph of where you came from.",
            "Read tab titles and relations", "Layout service", "Tree tabs", "Unverified", &[("Auto layout", "On")]),
        module("dev", "Developer panel", "Sidebar", "Community", "Developer", "0.6.1", "Network log and storage viewer in a side panel.",
            "Read page network activity", "None", "None", "Carbon 0.9 (sample)", &[("Dock", "Right")]),
        module("ai", "Assistant sidebar", "Sidebar", "Experimental", "Sidebars", "0.1.0", "An optional assistant panel. Off until you add it. Sample listing.",
            "Read page text when you ask", "None", "None", "Unverified", &[("Send page text", "Ask first")]),
    ];
    // Starting state taken from the design: these two are installed, and the dashboard has an update.
    for x in m.iter_mut() {
        if x.id == "wid" {
            x.installed = true;
            x.has_update = true;
            x.new_ver = "1.2.0".into();
        }
        if x.id == "mon" {
            x.installed = true;
        }
    }
    m
}

/// Builds one wizard provider (the buttons you pick inside a component row).
fn provider(name: &str, tag: &str, desc: &str, rec: bool) -> SetupProvider {
    SetupProvider {
        name: name.into(),
        tag: tag.into(),
        desc: desc.into(),
        rec: if rec { "Recommended".into() } else { String::new() },
        chosen: false,
    }
}

/// Builds one wizard component row; refresh() fills in the derived text.
fn comp(id: &str, name: &str, desc: &str, optional: bool, providers: Vec<SetupProvider>) -> SetupComp {
    SetupComp {
        id: id.into(),
        name: name.into(),
        desc: desc.into(),
        optional,
        on: !optional,       // required rows start on, optional ones off
        pick: String::new(),
        open: id == "password", // the first row starts expanded
        adding: false,
        providers,
        custom: Vec::new(),
        status: String::new(),
        status_set: false,
        button: String::new(),
    }
}

/// The 8 "Core components" of the setup wizard.
fn sample_setup_comps() -> Vec<SetupComp> {
    let built = "Built and maintained by Carbon.";
    let eng = "The engine’s own version.";
    vec![
        comp("password", "Password manager", "Stores sign-ins encrypted and fills them in.", false, vec![
            provider("Built-in", "Built-in", "Stays on this device.", true),
            provider("System keyring", "System", "Uses your operating system keyring.", false),
            provider("External app", "Third party", "Hands off to an app you already use.", false),
        ]),
        comp("bookmarks", "Bookmarks", "Folders, tags and search across saved pages.", false, vec![
            provider("Carbon", "Built-in", built, true),
            provider("Browser engine", "Engine", eng, false),
        ]),
        comp("history", "History", "A searchable timeline with retention rules.", false, vec![
            provider("Carbon", "Built-in", built, true),
            provider("Browser engine", "Engine", eng, false),
        ]),
        comp("downloads", "Downloads", "Pausable downloads and per-site folders.", false, vec![
            provider("Carbon", "Built-in", built, true),
            provider("Browser engine", "Engine", eng, false),
        ]),
        comp("extensions", "Extensions", "Installs and isolates extensions.", false, vec![
            provider("Engine format", "Engine", "Extensions in the engine’s native format.", true),
            provider("Mods only", "Built-in", "Only Carbon Bonds modules.", false),
        ]),
        comp("pdf", "PDF reader", "Opens PDFs in a tab with annotations.", false, vec![
            provider("Engine viewer", "Engine", "The engine’s own viewer.", true),
            provider("Carbon Reader", "Built-in", "Annotations and form filling.", false),
        ]),
        comp("sync", "Sync", "Keeps data in step across devices.", true, vec![
            provider("Carbon Sync", "Built-in", "End-to-end encrypted.", true),
            provider("WebDAV", "Self-hosted", "Your own server.", false),
            provider("Folder", "Local", "A folder you already sync.", false),
        ]),
        comp("translate", "Translation", "Translates pages.", true, vec![
            provider("On-device", "Built-in", "Page text stays on this computer.", true),
            provider("Remote service", "Third party", "Sends page text to a service.", false),
        ]),
    ]
}

/// The 6 "Starter mods" of the setup wizard.
fn sample_setup_mods() -> Vec<SetupMod> {
    let m = |id: &str, name: &str, cat: &str, desc: &str, perm: &str, warn: bool| SetupMod {
        id: id.into(),
        name: name.into(),
        cat: cat.into(),
        desc: desc.into(),
        perm: perm.into(),
        warn,
        selected: false,
    };
    vec![
        m("nightfall", "Nightfall", "Theme", "A low-contrast dark theme.", "Changes colours only", false),
        m("quiet", "Quiet Tabs", "Interface", "Folds idle tabs into one stack.", "Reads tab titles and addresses", true),
        m("paper", "Paper", "Theme", "Warm light theme, print-like type.", "Changes colours and fonts", false),
        m("focus", "Focus Timer", "Productivity", "Sidebar timer that pauses listed sites.", "Sidebar widget, blocks listed sites", true),
        m("cookie", "Cookie Jar", "Privacy", "Shows which cookies each site set.", "Reads cookies on all sites", true),
        m("inspect", "Inspector Plus", "Developer", "Network waterfall and layout overlays.", "Reads and changes all pages", true),
    ]
}

// ============================================================================================
// 5. SHARED: refresh, themes, screens
// ============================================================================================

impl State {
    /// Rebuilds everything the pages show that is derived from other fields.
    ///
    /// RULE OF THUMB: every handler that changes data ends with `self.refresh();`.
    /// (Text typed into text boxes is the exception: it is read live through methods instead.)
    fn refresh(&mut self) {
        self.refresh_tabs();
        self.refresh_workspaces();
        self.refresh_panel_and_menu();
        self.refresh_engines();
        self.refresh_config();
        self.refresh_setup();
    }

    // ---- which views fill the four slots of index.html (see its header comment) ----------------

    /// Top slot. Only Config uses it. "none" = nothing (no such file).
    pub fn v_top(&self) -> String {
        if self.screen == "config" { "config-top".into() } else { "none".into() }
    }
    /// Left slot.
    pub fn v_left(&self) -> String {
        if self.screen == "config" { "config-left".into() } else { "none".into() }
    }
    /// Main slot: the screen itself. Config shows the real browser here as its live preview.
    pub fn v_main(&self) -> String {
        if self.screen == "config" { "browser".into() } else { self.screen.clone() }
    }
    /// Right slot.
    pub fn v_right(&self) -> String {
        if self.screen == "config" { "config-right".into() } else { "none".into() }
    }

    /// Opens another screen: "browser", "setup", "config", "bonds" or "search".
    pub fn show_screen(&mut self, name: &str) {
        self.screen = name.into();
        self.menu_open = false;
        self.refresh();
    }

    /// Back to the browser (every other screen has a "Back to browser" button).
    pub fn show_browser(&mut self) {
        self.show_screen("browser");
    }

    /// "dark" or "light".
    pub fn set_theme(&mut self, theme: &str) {
        self.theme = theme.into();
        self.refresh();
    }

    /// "vertical" or "horizontal".
    pub fn set_layout(&mut self, layout: &str) {
        self.layout = layout.into();
        self.refresh();
    }

    // ---- small yes/no values the pages read like fields (no arguments, so allowed) ----------

    pub fn is_vertical(&self) -> bool {
        self.layout == "vertical"
    }
    pub fn is_horizontal(&self) -> bool {
        self.layout == "horizontal"
    }
    pub fn is_light(&self) -> bool {
        self.theme == "light"
    }
    pub fn is_dark(&self) -> bool {
        self.theme == "dark"
    }

    /// Inline style put on the root `.cr` element of every screen. This is how the Config
    /// sliders and accent colour reach the CSS: they change CSS variables (`--acc`, `--rad`)
    /// and the base font size. It is a method (not a field) so it follows the sliders live.
    pub fn root_style(&self) -> String {
        let mut s = format!("font-size:{}px;--rad:{}px;", self.font_size, self.radius / 2);
        if !self.accent.is_empty() {
            s.push_str(&format!("--acc:{};", self.accent));
        }
        s
    }

    /// Sidebar width in px (56 when collapsed to the icon rail).
    pub fn sidebar_px(&self) -> usize {
        if self.sidebar_open { [220, 264, 320][self.sidebar_width % 3] } else { 56 }
    }
}

// ============================================================================================
// 6. BROWSER: tabs, workspaces, address bar, menus   (page: views/browser.html)
// ============================================================================================

impl State {
    // ---- derived data ------------------------------------------------------------------------

    /// Rebuilds the tab lists and the "current page" fields from `all_tabs`.
    fn refresh_tabs(&mut self) {
        // 1. Make sure the active tab belongs to the current workspace (it may not after a switch).
        let in_ws: Vec<usize> = self.all_tabs.iter().filter(|t| t.ws == self.ws).map(|t| t.id).collect();
        if !in_ws.contains(&self.active_id) {
            self.active_id = self.default_tab();
        }
        let active = self.active_id;
        let tree = self.mod_tabs == "tree";

        // 2. Mark which tab is active.
        for t in self.all_tabs.iter_mut() {
            t.active = t.id == active;
        }

        // 3. Split the current workspace's tabs into the three groups the sidebar draws.
        self.ws_tabs = self.all_tabs.iter().filter(|t| t.ws == self.ws).map(copy_tab).collect();
        self.pinned = self.ws_tabs.iter().filter(|t| t.pinned).map(copy_tab).collect();
        self.group_tabs = self.ws_tabs.iter().filter(|t| !t.pinned && !t.group.is_empty()).map(copy_tab).collect();
        self.rest_tabs = self.ws_tabs.iter().filter(|t| !t.pinned && t.group.is_empty()).map(copy_tab).collect();

        // 4. Tree tabs: give every row its "├─" / "└─" prefix (the last row of a list gets "└─").
        for list in [&mut self.group_tabs, &mut self.rest_tabs] {
            let last = list.len().saturating_sub(1);
            for (i, t) in list.iter_mut().enumerate() {
                t.pre = if !tree { String::new() } else if i == last { "└─".into() } else { "├─".into() };
            }
        }

        // 5. Group header text.
        self.has_group = !self.group_tabs.is_empty();
        self.group_name = self.group_tabs.first().map(|t| t.group.clone()).unwrap_or_default();
        self.group_label = if tree { format!("~/{}", self.group_name.to_lowercase().replace(' ', "-")) } else { self.group_name.clone() };
        self.tab_count = self.ws_tabs.len();

        // 6. What the page area shows: the active tab's address and sample page type.
        match self.all_tabs.iter().find(|t| t.id == active).map(copy_tab) {
            Some(t) => {
                self.cur_title = t.title;
                self.cur_host = t.host;
                self.cur_path = t.path;
                self.page = t.page;
            }
            None => {
                // no tabs left in this workspace: show the new-tab page
                self.cur_title = "New tab".into();
                self.cur_host = "carbon.example".into();
                self.cur_path = "/".into();
                self.page = "newtab".into();
            }
        }
    }

    /// The tab that is shown when nothing valid is selected.
    fn default_tab(&self) -> usize {
        let mine: Vec<&Tab> = self.all_tabs.iter().filter(|t| t.ws == self.ws).collect();
        if self.ws == "work" {
            if let Some(t) = mine.iter().find(|t| t.title == "Module contracts") {
                return t.id;
            }
        }
        mine.iter().find(|t| t.page == "article").or(mine.first()).map(|t| t.id).unwrap_or(0)
    }

    /// Per-workspace counters and the current workspace's name / icon / colour.
    fn refresh_workspaces(&mut self) {
        let now = self.ws.clone();
        let default_name = self.engine_name_of(&self.default_engine.clone());
        // engine names first (needs &self), then write them into the workspaces
        let names: Vec<(String, String)> = self
            .workspaces
            .iter()
            .map(|w| {
                if w.search_engine.is_empty() {
                    (default_name.clone(), format!("Default · {default_name}"))
                } else {
                    let n = self.engine_name_of(&w.search_engine);
                    (n.clone(), n)
                }
            })
            .collect();
        for (w, (name, label)) in self.workspaces.iter_mut().zip(names) {
            w.current = w.id == now;
            w.tabs = self.all_tabs.iter().filter(|t| t.ws == w.id).count();
            w.search_engine_name = name;
            w.engine_label = label;
        }
        if let Some(w) = self.workspaces.iter().find(|w| w.current) {
            self.ws_name = w.name.clone();
            self.ws_icon = w.icon.clone();
            self.ws_color = w.color.clone();
        }
    }

    /// Side panel header buttons + rows, bookmark tiles, and the main menu.
    fn refresh_panel_and_menu(&mut self) {
        let current = self.panel_tab.clone();
        self.panel_tabs = [
            ("bookmarks", IC_BOOKMARK, "Bookmarks"),
            ("history", IC_HISTORY, "History"),
            ("downloads", IC_DL, "Downloads"),
            ("ext", IC_BLOCKS, "Extensions"),
        ]
        .iter()
        .map(|(key, icon, name)| PanelTab { key: (*key).into(), name: (*name).into(), icon: (*icon).into(), current: *key == current })
        .collect();
        self.panel_title = self.panel_tabs.iter().find(|p| p.current).map(|p| p.name.clone()).unwrap_or_default();
        self.panel_rows = match self.panel_tab.as_str() {
            "history" => rows(&HISTORY),
            "downloads" => rows(&DOWNLOADS),
            "ext" => rows(&EXTENSIONS),
            _ => rows(&BOOKMARKS),
        };
        self.bookmarks = rows(&BOOKMARKS);

        // Main menu. The labels of "layout" and "theme" say what clicking will switch TO.
        let other_layout = if self.layout == "vertical" { "horizontal" } else { "vertical" };
        let other_theme = if self.theme == "dark" { "light" } else { "dark" };
        self.menu_items = vec![
            item("window", "New window", "ctrl n"),
            item("newtab", "Show new-tab page", ""),
            item("search", "Search engines…", ""),
            item("bonds", "Carbon Bonds", ""),
            item("config", "Carbon Config", ""),
            item("layout", &format!("Switch to {other_layout} layout"), ""),
            item("theme", &format!("Switch to {other_theme} theme"), ""),
            rule(),
            item("reader", "Reader mode", ""),
            item("pip", "Picture-in-picture", ""),
            item("split", "Split view", ""),
            rule(),
            item("setup", "Initial setup", ""),
        ];
    }

    // ---- values read live (they depend on text typed into a box) ------------------------------

    /// The engine used by the current workspace: its own choice, else the default.
    fn current_engine_id(&self) -> String {
        let own = self.workspaces.iter().find(|w| w.current).map(|w| w.search_engine.clone()).unwrap_or_default();
        if own.is_empty() { self.default_engine.clone() } else { own }
    }

    /// Name of the engine used by the current workspace ("DuckDuckGo").
    pub fn engine_name(&self) -> String {
        self.engine_name_of(&self.current_engine_id())
    }

    /// Its shortcut ("!ddg").
    pub fn engine_key(&self) -> String {
        let id = self.current_engine_id();
        self.engines.iter().find(|e| e.id == id).map(|e| e.kw.clone()).unwrap_or_default()
    }

    /// The row of shortcut buttons under the address bar. A method so edits to a shortcut on the
    /// Search screen show up immediately.
    pub fn chips(&self) -> Vec<Chip> {
        let cur = self.current_engine_id();
        self.engines.iter().map(|e| Chip { key: e.id.clone(), short: e.kw.clone(), current: e.id == cur }).collect()
    }

    /// Splits what was typed: `!k cats` -> (kagi, "cats"); plain text -> (current engine, text).
    fn parse_query(&self) -> (String, String) {
        let q = self.q.trim();
        if q.starts_with('!') {
            if let Some((word, text)) = q.split_once(' ') {
                if let Some(e) = self.engines.iter().find(|e| e.kw == word) {
                    return (e.id.clone(), text.trim().into());
                }
            }
        }
        (self.current_engine_id(), q.into())
    }

    /// Rows under the address bar. Read live, so it follows each letter you type.
    pub fn suggestions(&self) -> Vec<Suggestion> {
        let (eng, text) = self.parse_query();
        let one_off = eng != self.current_engine_id(); // a `!bang` was used
        let mut out = Vec::new();

        // First row: search for the typed text.
        if !text.is_empty() {
            out.push(Suggestion {
                label: format!("Search {} for “{}”", self.engine_name_of(&eng), text),
                hint: if one_off { "one-off".into() } else { "Enter".into() },
                icon: IC_SEARCH.into(),
                focus: true,
            });
        }
        // Then up to three open tabs / bookmarks that match.
        let needle = text.to_lowercase();
        let mut pool: Vec<(String, String)> = self.ws_tabs.iter().map(|t| (t.title.clone(), t.host.clone())).collect();
        pool.extend(BOOKMARKS.iter().map(|(a, b)| ((*a).to_string(), (*b).to_string())));
        for (a, b) in pool.into_iter().filter(|(a, _)| needle.is_empty() || a.to_lowercase().contains(&needle)).take(3) {
            out.push(Suggestion { label: a, hint: b, icon: IC_TAB.into(), focus: false });
        }
        // Finally two made-up "keep typing" ideas.
        if !text.is_empty() {
            for extra in ["guide", "docs"] {
                out.push(Suggestion { label: format!("{text} {extra}"), hint: "suggestion".into(), icon: IC_SEARCH.into(), focus: false });
            }
        }
        out
    }

    // ---- tabs --------------------------------------------------------------------------------

    /// A tab was clicked in the sidebar / tab strip.
    pub fn pick_tab(&mut self, id: usize) {
        if self.all_tabs.iter().any(|t| t.id == id) {
            self.active_id = id;
        }
        self.menu_open = false;
        self.refresh();
    }

    /// The little x on a tab.
    pub fn close_tab(&mut self, id: usize) {
        self.all_tabs.retain(|t| t.id != id);
        self.refresh();
    }

    /// "New Tab": opens the address bar in "new tab" mode. The tab itself is created by navigate().
    pub fn new_tab(&mut self) {
        self.omni_open = true;
        self.new_mode = true;
        self.q.clear();
        self.menu_open = false;
        self.refresh();
    }

    /// Turns the current tab into the new-tab page (so the dashboard mods can be seen).
    pub fn show_newtab(&mut self) {
        let id = self.active_id;
        if let Some(t) = self.all_tabs.iter_mut().find(|t| t.id == id) {
            t.page = "newtab".into();
            t.title = "New tab".into();
            t.fav = "+".into();
        }
        self.refresh();
    }

    /// A workspace dot / row was clicked.
    pub fn pick_workspace(&mut self, id: &str) {
        self.ws = id.into();
        self.active_id = 0; // refresh() will choose that workspace's default tab
        self.menu_open = false;
        self.ws_manager = false;
        self.refresh();
    }

    // ---- address bar ---------------------------------------------------------------------------

    pub fn open_omni(&mut self) {
        self.omni_open = true;
        self.new_mode = false;
        self.menu_open = false;
        self.refresh();
    }

    pub fn close_omni(&mut self) {
        self.omni_open = false;
        self.new_mode = false;
        self.q.clear();
        self.refresh();
    }

    /// Enter pressed in the address bar: open the address, or search.
    pub fn go(&mut self) {
        let (eng, text) = self.parse_query();
        self.navigate(&eng, &text);
    }

    /// A suggestion row was clicked (`index` = its position in suggestions()).
    pub fn pick_suggestion(&mut self, index: usize) {
        let (eng, text) = self.parse_query();
        let list = self.suggestions();
        let Some(s) = list.get(index) else { return };
        if s.focus && !text.is_empty() {
            self.navigate(&eng, &text); // the first row = search what I typed
        } else {
            // a tab/bookmark row opens its address; a "suggestion" row searches its text
            let target = if s.icon == IC_TAB { s.hint.clone() } else { s.label.clone() };
            let cur = self.current_engine_id();
            self.navigate(&cur, &target);
        }
    }

    /// Opens `text` as an address (if it looks like one) or searches for it with engine `eng`.
    /// Replaces the current tab, or creates a new one when the bar was opened with New Tab.
    fn navigate(&mut self, eng: &str, text: &str) {
        let text = text.trim().to_string();
        if text.is_empty() {
            self.close_omni();
            return;
        }
        let looks_like_url = !text.contains(' ') && text.contains('.');
        let id = if self.new_mode {
            self.next_id += 1;
            let ws = self.ws.clone();
            self.all_tabs.push(tab(self.next_id, &ws, "New tab", "+", "carbon.example", "/", "article"));
            self.next_id
        } else {
            self.active_id
        };
        let engine_name = self.engine_name_of(eng);
        if let Some(t) = self.all_tabs.iter_mut().find(|t| t.id == id) {
            if looks_like_url {
                // "Open an address": always shows the sample article.
                t.host = text.trim_start_matches("https://").trim_start_matches("http://").to_string();
                t.path = "/".into();
                t.page = "article".into();
                t.title = "On quiet interfaces".into();
                t.fav = "O".into();
            } else {
                // "Search": shows the sample results page.
                t.host = format!("{}.example", engine_name.to_lowercase().replace(' ', ""));
                t.path = format!("/?q={}", text.replace(' ', "+"));
                t.page = "results".into();
                t.title = text.clone();
                t.fav = text.chars().next().map(|c| c.to_uppercase().to_string()).unwrap_or_default();
                self.results_query = text.clone();
                self.results_engine = engine_name;
            }
        }
        self.active_id = id;
        self.omni_open = false;
        self.new_mode = false;
        self.q.clear();
        self.refresh();
    }

    /// A shortcut chip was clicked: use that engine in the current workspace.
    pub fn set_engine(&mut self, id: &str) {
        let ws = self.ws.clone();
        if let Some(w) = self.workspaces.iter_mut().find(|w| w.id == ws) {
            w.search_engine = id.into();
        }
        self.refresh();
    }

    /// The engine button inside the address bar: next engine in the list.
    pub fn cycle_engine(&mut self) {
        let cur = self.current_engine_id();
        let i = self.engines.iter().position(|e| e.id == cur).unwrap_or(0);
        if let Some(next) = self.engines.get((i + 1) % self.engines.len().max(1)).map(|e| e.id.clone()) {
            self.set_engine(&next);
        }
    }

    /// Reload button. The design flashes it for 0.9 s; weft handlers cannot sleep, so it toggles.
    pub fn reload(&mut self) {
        self.loading = !self.loading;
        self.refresh();
    }

    // ---- sidebar, panels, overlays ---------------------------------------------------------------

    pub fn toggle_sidebar(&mut self) {
        self.sidebar_open = !self.sidebar_open;
        self.refresh();
    }

    /// The thin handle on the sidebar edge: cycles 220 -> 264 -> 320 px.
    pub fn cycle_sidebar_width(&mut self) {
        self.sidebar_width = (self.sidebar_width + 1) % 3;
        self.refresh();
    }

    pub fn toggle_menu(&mut self) {
        self.menu_open = !self.menu_open;
        self.refresh();
    }

    pub fn toggle_panel(&mut self) {
        self.panel_open = !self.panel_open;
        self.refresh();
    }

    pub fn pick_panel_tab(&mut self, key: &str) {
        self.panel_tab = key.into();
        self.refresh();
    }

    pub fn toggle_palette(&mut self) {
        self.palette = !self.palette;
        self.refresh();
    }

    pub fn open_ws_manager(&mut self) {
        self.ws_manager = true;
        self.refresh();
    }

    pub fn close_ws_manager(&mut self) {
        self.ws_manager = false;
        self.refresh();
    }

    pub fn close_reader(&mut self) {
        self.reader = false;
        self.refresh();
    }

    pub fn close_pip(&mut self) {
        self.pip = false;
        self.refresh();
    }

    /// A line of the main menu was clicked. `key` comes from MenuItem.key.
    pub fn menu_action(&mut self, key: &str) {
        self.menu_open = false;
        match key {
            // switch things on the spot
            "layout" => self.layout = if self.layout == "vertical" { "horizontal".into() } else { "vertical".into() },
            "theme" => self.theme = if self.theme == "dark" { "light".into() } else { "dark".into() },
            "reader" => self.reader = !self.reader,
            "pip" => self.pip = !self.pip,
            "split" => self.split = !self.split,
            "newtab" => self.show_newtab(),
            // open another screen
            "setup" | "config" | "bonds" | "search" => self.screen = key.into(),
            // "window" is in the design but there is only one window in weft yet
            _ => {}
        }
        self.refresh();
    }
}

// ============================================================================================
// 7. SEARCH ENGINES   (page: views/search.html)
// ============================================================================================

impl State {
    /// Marks the default engine and fills the "Built-in"/"Custom" label of each row.
    fn refresh_engines(&mut self) {
        let def = self.default_engine.clone();
        for e in self.engines.iter_mut() {
            e.is_default = e.id == def;
            e.tag = if e.builtin { "Built-in".into() } else { "Custom".into() };
        }
    }

    /// The round button on a row: make this engine the default.
    pub fn set_default_engine(&mut self, id: &str) {
        self.default_engine = id.into();
        self.refresh();
    }

    /// The up arrow of row `index`.
    pub fn move_engine_up(&mut self, index: usize) {
        if index > 0 && index < self.engines.len() {
            self.engines.swap(index, index - 1);
        }
        self.refresh();
    }

    /// The down arrow of row `index`.
    pub fn move_engine_down(&mut self, index: usize) {
        if index + 1 < self.engines.len() {
            self.engines.swap(index, index + 1);
        }
        self.refresh();
    }

    /// "Remove" on row `index`. The last engine cannot be removed.
    pub fn remove_engine(&mut self, index: usize) {
        if self.engines.len() > 1 && index < self.engines.len() {
            let gone = self.engines.remove(index).id;
            // anything that used it falls back to the default; if it WAS the default, pick the first
            if self.default_engine == gone {
                self.default_engine = self.engines[0].id.clone();
            }
            for w in self.workspaces.iter_mut() {
                if w.search_engine == gone {
                    w.search_engine.clear();
                }
            }
        }
        self.refresh();
    }

    /// "Add engine": checks the form and appends a custom engine.
    pub fn add_engine(&mut self) {
        let name = self.new_name.trim().to_string();
        let url = self.new_url.trim().to_string();
        let kw = if self.new_kw.trim().is_empty() {
            format!("!{}", name.to_lowercase().replace(' ', ""))
        } else {
            self.new_kw.trim().to_string()
        };
        if name.is_empty() {
            self.new_msg = "Give it a name.".into();
            self.new_ok = false;
        } else if !url.starts_with("http") || !url.contains("%s") {
            self.new_msg = "URL must start with https:// and contain %s.".into();
            self.new_ok = false;
        } else if self.engines.iter().any(|e| e.kw == kw) {
            self.new_msg = "That shortcut is already used.".into();
            self.new_ok = false;
        } else {
            let id = format!("c{}", self.engines.len());
            self.engines.push(Engine { id, name, kw, url, builtin: false, tag: String::new(), is_default: false });
            self.new_name.clear();
            self.new_kw.clear();
            self.new_url.clear();
            self.new_msg = "Added.".into();
            self.new_ok = true;
        }
        self.refresh();
    }

    /// The "Per workspace" buttons: cycle that workspace through (default) -> each engine -> ...
    pub fn cycle_workspace_engine(&mut self, ws_id: &str) {
        let mut options: Vec<String> = vec![String::new()]; // "" = use the default
        options.extend(self.engines.iter().map(|e| e.id.clone()));
        if let Some(w) = self.workspaces.iter_mut().find(|w| w.id == ws_id) {
            let at = options.iter().position(|o| *o == w.search_engine).unwrap_or(0);
            w.search_engine = options[(at + 1) % options.len()].clone();
        }
        self.refresh();
    }

    /// The grey line at the bottom: what the default engine would open for "carbon browser".
    pub fn engine_test(&self) -> String {
        let url = self.engines.iter().find(|e| e.is_default).map(|e| e.url.clone()).unwrap_or_default();
        url.replace("%s", "carbon%20browser")
    }

    /// Rows of the "Per workspace" box.
    pub fn ws_engine_rows(&self) -> Vec<WsEngineRow> {
        self.workspaces
            .iter()
            .map(|w| WsEngineRow { id: w.id.clone(), name: w.name.clone(), engine: w.engine_label.clone() })
            .collect()
    }

    fn engine_name_of(&self, id: &str) -> String {
        self.engines.iter().find(|e| e.id == id).map(|e| e.name.clone()).unwrap_or_else(|| "DuckDuckGo".into())
    }
}

// ============================================================================================
// 8. CONFIG   (page: views/config.html)
// ============================================================================================
//
// Config chooses which "mod" fills each part of the browser. Five parts really change the
// browser (nav, tabs, toolbar, dash, status). The others (search, ws, side, content) only
// explain themselves. The preview on the page IS the browser, so changes show up instantly.

/// The slots on the left, in order: (key, title).
const CONFIG_SLOTS: [(&str, &str); 9] = [
    ("nav", "Address bar and navigation"),
    ("search", "Search"),
    ("tabs", "Tab system"),
    ("ws", "Workspace switcher"),
    ("side", "Sidebar"),
    ("toolbar", "Toolbar"),
    ("content", "Content area"),
    ("dash", "Dashboard (new tab)"),
    ("status", "Status bar"),
];

/// Choices of a slot: (value, name, source tag, description). Empty for slots without mods.
fn slot_options(key: &str) -> Vec<(&'static str, &'static str, &'static str, &'static str)> {
    match key {
        "nav" => vec![
            ("default", "Carbon address bar", "Built-in", "Rounded bar with engine switcher."),
            ("terminal", "Terminal navigation", "Bonds · official", "Prompt-style bar, monospace."),
        ],
        "tabs" => vec![
            ("default", "Tab list", "Built-in", "Pinned tabs, groups, hover close."),
            ("tree", "Tree tabs", "Bonds · official", "Groups shown as an indented tree."),
        ],
        "toolbar" => vec![
            ("default", "Full toolbar", "Built-in", "Extensions, privacy, downloads, profile."),
            ("minimal", "Minimal toolbar", "Bonds · official", "Downloads and menu only."),
        ],
        "dash" => vec![
            ("default", "Calm start page", "Built-in", "Greeting, search and bookmarks."),
            ("widgets", "Widget dashboard", "Bonds · official", "Bookmarks, weather, calendar, system."),
        ],
        "status" => vec![
            ("off", "Hidden", "Built-in", "No status bar."),
            ("monitor", "Resource monitor", "Bonds · official", "Network, memory, CPU, privacy, downloads."),
        ],
        _ => Vec::new(),
    }
}

impl State {
    /// Keeps the JSON text box in step with the real settings (unless you are mid-edit: it is
    /// only rewritten by actions, never while typing).
    fn refresh_config(&mut self) {
        self.config_edit = self.config_json();
    }

    /// The value of a mod slot, e.g. mod_value("tabs") == "tree".
    fn mod_value(&self, key: &str) -> String {
        match key {
            "nav" => self.mod_nav.clone(),
            "tabs" => self.mod_tabs.clone(),
            "toolbar" => self.mod_toolbar.clone(),
            "dash" => self.mod_dash.clone(),
            "status" => self.mod_status.clone(),
            _ => String::new(),
        }
    }

    fn set_mod_value(&mut self, key: &str, value: &str) {
        match key {
            "nav" => self.mod_nav = value.into(),
            "tabs" => self.mod_tabs = value.into(),
            "toolbar" => self.mod_toolbar = value.into(),
            "dash" => self.mod_dash = value.into(),
            "status" => self.mod_status = value.into(),
            _ => {}
        }
    }

    /// Left list: "Browser" > every slot, with the chosen option's source on the right.
    pub fn config_tree(&self) -> Vec<ConfigNode> {
        CONFIG_SLOTS
            .iter()
            .map(|(key, title)| {
                let value = self.mod_value(key);
                let state = slot_options(key)
                    .iter()
                    .find(|o| o.0 == value)
                    .map(|o| o.2.to_string())
                    .unwrap_or_else(|| "Built-in".into());
                ConfigNode { key: (*key).into(), name: (*title).into(), state, current: self.config_sel == *key }
            })
            .collect()
    }

    /// Right panel title: the selected slot's name.
    pub fn config_title(&self) -> String {
        CONFIG_SLOTS.iter().find(|s| s.0 == self.config_sel).map(|s| s.1.to_string()).unwrap_or_default()
    }

    /// Right panel text under the title.
    pub fn config_note(&self) -> String {
        match self.config_sel.as_str() {
            "ws" => "The workspace switcher is built in. No replacement is installed. Browse Carbon Bonds for workspace managers.".into(),
            "side" => "Sidebar panels are built in. Toggle the panel below.".into(),
            "content" => "The content area is built in and cannot be replaced.".into(),
            "search" => "Engines, shortcuts and per-workspace choices live in Settings → Search engines.".into(),
            _ => "Replace this slot with any compatible module. Tabs, workspaces and bookmarks are kept.".into(),
        }
    }

    /// The choices for the selected slot (empty for slots that cannot be replaced).
    pub fn config_options(&self) -> Vec<ConfigOption> {
        let value = self.mod_value(&self.config_sel);
        slot_options(&self.config_sel)
            .iter()
            .map(|(v, name, src, desc)| ConfigOption {
                value: (*v).into(),
                name: (*name).into(),
                src: (*src).into(),
                desc: (*desc).into(),
                current: *v == value,
            })
            .collect()
    }

    pub fn config_has_options(&self) -> bool {
        !slot_options(&self.config_sel).is_empty()
    }

    /// Only the "Sidebar" slot has the show/hide panel button.
    pub fn config_is_side(&self) -> bool {
        self.config_sel == "side"
    }

    pub fn panel_button_label(&self) -> String {
        if self.panel_open { "Hide sidebar panel".into() } else { "Show sidebar panel".into() }
    }

    pub fn animations_label(&self) -> String {
        if self.animations { "on".into() } else { "off".into() }
    }

    /// The four accent dots: default (theme colour), sage, clay, periwinkle.
    pub fn accent_swatches(&self) -> Vec<Swatch> {
        [("default", "#E6D5B3", ""), ("sage", "#9EC5B0", "#9EC5B0"), ("clay", "#D9A98B", "#D9A98B"), ("periwinkle", "#A9B4E6", "#A9B4E6")]
            .iter()
            .map(|(name, show, value)| Swatch { name: (*name).into(), color: (*show).into(), current: self.accent == *value })
            .collect()
    }

    // ---- handlers ----

    /// A line in the left list was clicked.
    pub fn config_select(&mut self, key: &str) {
        self.config_sel = key.into();
        // the Dashboard only shows on the new-tab page, so show it in the preview
        if key == "dash" {
            self.show_newtab();
        }
        self.refresh();
    }

    /// A choice in the right panel was clicked (value = "tree", "terminal"...).
    pub fn config_pick(&mut self, value: &str) {
        let key = self.config_sel.clone();
        self.set_mod_value(&key, value);
        self.refresh();
    }

    /// An accent dot. `name` is "default" | "sage" | "clay" | "periwinkle".
    pub fn set_accent(&mut self, name: &str) {
        self.accent = match name {
            "sage" => "#9EC5B0".into(),
            "clay" => "#D9A98B".into(),
            "periwinkle" => "#A9B4E6".into(),
            _ => String::new(),
        };
        self.refresh();
    }

    /// The "Animations" button. (Saved in the JSON; weft cannot animate yet.)
    pub fn toggle_animations(&mut self) {
        self.animations = !self.animations;
        self.refresh();
    }

    /// "Restore defaults".
    pub fn config_reset(&mut self) {
        self.layout = "vertical".into();
        self.theme = "dark".into();
        self.accent.clear();
        self.font_size = 13;
        self.radius = 12;
        self.animations = true;
        self.mod_nav = "default".into();
        self.mod_tabs = "default".into();
        self.mod_toolbar = "default".into();
        self.mod_dash = "default".into();
        self.mod_status = "off".into();
        self.panel_open = false;
        self.refresh();
        self.config_msg = "Defaults restored.".into();
    }

    /// The whole configuration as JSON text (shown in the box at the bottom right).
    pub fn config_json(&self) -> String {
        format!(
            "{{\n \"layout\": \"{}\",\n \"theme\": \"{}\",\n \"modules\": {{\n  \"nav\": \"{}\",\n  \"tabs\": \"{}\",\n  \"toolbar\": \"{}\",\n  \"dash\": \"{}\",\n  \"status\": \"{}\"\n }},\n \"tokens\": {{\n  \"accent\": \"{}\",\n  \"textSize\": {},\n  \"radius\": {},\n  \"animations\": {}\n }}\n}}",
            self.layout,
            self.theme,
            self.mod_nav,
            self.mod_tabs,
            self.mod_toolbar,
            self.mod_dash,
            self.mod_status,
            if self.accent.is_empty() { "default" } else { &self.accent },
            self.font_size,
            self.radius,
            self.animations
        )
    }

    /// "Apply" under the JSON box: reads the text you edited and applies what it understands.
    pub fn config_apply(&mut self) {
        // `weft::Value` is serde_json's Value, so `.parse()` reads JSON text.
        let Ok(v) = self.config_edit.parse::<weft::Value>() else {
            self.config_msg = "That is not valid JSON.".into();
            return;
        };
        if let Some(x) = v.get("layout").and_then(|x| x.as_str()) {
            self.layout = if x == "horizontal" { "horizontal".into() } else { "vertical".into() };
        }
        if let Some(x) = v.get("theme").and_then(|x| x.as_str()) {
            self.theme = if x == "light" { "light".into() } else { "dark".into() };
        }
        if let Some(m) = v.get("modules") {
            for key in ["nav", "tabs", "toolbar", "dash", "status"] {
                if let Some(x) = m.get(key).and_then(|x| x.as_str()) {
                    // only accept values that are in the slot's option list
                    if slot_options(key).iter().any(|o| o.0 == x) {
                        self.set_mod_value(key, x);
                    }
                }
            }
        }
        if let Some(t) = v.get("tokens") {
            if let Some(n) = t.get("textSize").and_then(|x| x.as_i64()) {
                self.font_size = (n as i32).clamp(12, 16);
            }
            if let Some(n) = t.get("radius").and_then(|x| x.as_i64()) {
                self.radius = (n as i32).clamp(0, 20);
            }
            if let Some(b) = t.get("animations").and_then(|x| x.as_bool()) {
                self.animations = b;
            }
            if let Some(a) = t.get("accent").and_then(|x| x.as_str()) {
                self.accent = if a == "default" { String::new() } else { a.into() };
            }
        }
        self.refresh();
        self.config_msg = "Applied.".into();
    }
}

// ============================================================================================
// 9. BONDS   (page: views/bonds.html)   a make-believe module store; nothing is downloaded
// ============================================================================================

impl State {
    /// The module whose details are open.
    fn bonds_module(&self) -> Option<&Module> {
        self.modules.iter().find(|m| m.id == self.bonds_sel).or(self.modules.first())
    }

    /// Does module `m` pass the view / category / tier / search-box filters?
    fn bonds_matches(&self, m: &Module) -> bool {
        let view_ok = match self.bonds_view.as_str() {
            "Installed" => m.installed,
            "Updates" => m.has_update,
            _ => true,
        };
        let cat_ok = self.bonds_cat == "All" || m.cat == self.bonds_cat;
        let tier_ok = self.bonds_tier == "All" || m.tier == self.bonds_tier;
        let q = self.bonds_query.trim().to_lowercase();
        let query_ok = q.is_empty() || format!("{}{}", m.name, m.desc).to_lowercase().contains(&q);
        view_ok && cat_ok && tier_ok && query_ok
    }

    fn module_state(m: &Module) -> String {
        if !m.installed {
            "Not installed".into()
        } else if m.has_update {
            "Update available".into()
        } else {
            "Installed".into()
        }
    }

    fn module_card(&self, m: &Module) -> ModuleCard {
        ModuleCard {
            id: m.id.clone(),
            name: m.name.clone(),
            slot: m.slot.clone(),
            tier: m.tier.clone(),
            desc: m.desc.clone(),
            state: Self::module_state(m),
            installed: m.installed,
            current: self.bonds_sel == m.id,
        }
    }

    // ---- values the page reads ----

    /// Left list: Discover / Installed / Updates with counts.
    pub fn bonds_views(&self) -> Vec<Filter> {
        let n_all = self.modules.len().to_string();
        let n_inst = self.modules.iter().filter(|m| m.installed).count().to_string();
        let n_upd = self.modules.iter().filter(|m| m.has_update).count().to_string();
        [("Discover", n_all), ("Installed", n_inst), ("Updates", n_upd)]
            .into_iter()
            .map(|(name, count)| Filter { current: self.bonds_view == name, name: name.into(), count })
            .collect()
    }

    /// Left list: "All" plus every category used by a module.
    pub fn bonds_cats(&self) -> Vec<Filter> {
        let mut cats = vec!["All".to_string()];
        for m in &self.modules {
            if !cats.contains(&m.cat) {
                cats.push(m.cat.clone());
            }
        }
        cats.into_iter().map(|c| Filter { current: self.bonds_cat == c, name: c, count: String::new() }).collect()
    }

    /// Top row buttons: All / Official / Community / Experimental.
    pub fn bonds_tiers(&self) -> Vec<Filter> {
        ["All", "Official", "Community", "Experimental"]
            .iter()
            .map(|t| Filter { name: (*t).into(), count: String::new(), current: self.bonds_tier == *t })
            .collect()
    }

    /// The grid of cards (after filters).
    pub fn bonds_items(&self) -> Vec<ModuleCard> {
        self.modules.iter().filter(|m| self.bonds_matches(m)).map(|m| self.module_card(m)).collect()
    }

    /// The Featured banner shows only on the unfiltered Discover view.
    pub fn bonds_show_featured(&self) -> bool {
        self.bonds_view == "Discover" && self.bonds_cat == "All" && self.bonds_query.trim().is_empty()
    }

    /// The featured module (Widget dashboard).
    pub fn bonds_featured(&self) -> ModuleCard {
        let m = self.modules.iter().find(|m| m.id == "wid").unwrap_or(&self.modules[0]);
        self.module_card(m)
    }

    /// Everything for the details panel on the right.
    pub fn bonds_detail(&self) -> ModuleDetail {
        let m = self.bonds_module().unwrap_or(&self.modules[0]);
        // Another installed module in the same slot would be replaced by installing this one.
        let rival = self.modules.iter().find(|x| x.installed && x.slot == m.slot && x.id != m.id && !m.installed);
        let experimental = m.tier == "Experimental" && !m.installed;
        ModuleDetail {
            id: m.id.clone(),
            name: m.name.clone(),
            slot: m.slot.clone(),
            tier: m.tier.clone(),
            desc: m.desc.clone(),
            version: if m.has_update { format!("{} → {} available", m.ver, m.new_ver) } else { m.ver.clone() },
            compat: m.compat.clone(),
            perms: m.perms.clone(),
            deps: m.deps.clone(),
            conf: m.conf.clone(),
            options: m.options.iter().map(|o| ModOpt { name: o.name.clone(), value: o.value.clone() }).collect(),
            installed: m.installed,
            can_update: m.has_update,
            can_install: !m.installed,
            install_label: rival.map(|r| format!("Replace {}", r.name)).unwrap_or_else(|| "Install".into()),
            warn: rival.is_some() || experimental,
            warn_text: match rival {
                Some(r) => format!("Fills the same slot as {}. Installing replaces it, and you can switch back.", r.name),
                None => "Experimental. May change or break between releases.".into(),
            },
        }
    }

    // ---- handlers ----

    pub fn bonds_set_view(&mut self, name: &str) {
        self.bonds_view = name.into();
        self.refresh();
    }

    pub fn bonds_set_cat(&mut self, name: &str) {
        self.bonds_cat = name.into();
        self.refresh();
    }

    pub fn bonds_set_tier(&mut self, name: &str) {
        self.bonds_tier = name.into();
        self.refresh();
    }

    /// A card was clicked: open its details.
    pub fn bonds_select(&mut self, id: &str) {
        self.bonds_sel = id.into();
        self.bonds_note.clear();
        self.refresh();
    }

    /// "Install" / "Replace X". Installing a module removes any other module in the same slot.
    pub fn bonds_install(&mut self) {
        let Some(m) = self.bonds_module().map(|m| (m.id.clone(), m.slot.clone(), m.name.clone())) else { return };
        for x in self.modules.iter_mut() {
            if x.slot == m.1 && x.id != m.0 {
                x.installed = false; // the rival is replaced
                x.has_update = false;
            }
            if x.id == m.0 {
                x.installed = true;
            }
        }
        self.bonds_note = format!("{} installed (sample). Previous setup kept for restore.", m.2);
        self.refresh();
    }

    /// "Update".
    pub fn bonds_update(&mut self) {
        let id = self.bonds_sel.clone();
        if let Some(x) = self.modules.iter_mut().find(|x| x.id == id) {
            x.has_update = false;
            x.ver = x.new_ver.clone();
            self.bonds_note = format!("Updated to {}.", x.ver);
        }
        self.refresh();
    }

    /// "Remove".
    pub fn bonds_remove(&mut self) {
        let id = self.bonds_sel.clone();
        if let Some(x) = self.modules.iter_mut().find(|x| x.id == id) {
            x.installed = false;
            x.has_update = false;
            self.bonds_note = format!("{} removed. The slot falls back to the built-in module.", x.name);
        }
        self.refresh();
    }

    /// A line in the "Configuration" box.
    pub fn bonds_option(&mut self) {
        self.bonds_note = "Option editing is not wired in this prototype.".into();
        self.refresh();
    }
}

// ============================================================================================
// 10. SETUP   (page: views/setup.html)   the first-run wizard
// ============================================================================================
//
// The wizard steps depend on the mode you pick:
//   Simple:   welcome mode layout engine look review install done
//   Advanced: ...adds components, privacy, mods
//   Tinkerer: ...adds networking
//   NERD:     same steps as Tinkerer, and the review shows a config file.
//
// Layout / theme / accent / density are applied LIVE (so the preview on the Appearance step is
// the real browser). "Launch Carbon" on the last step just opens the browser.

impl State {
    /// Fills the derived text of each component row (status line, button label, chosen mark).
    fn refresh_setup(&mut self) {
        for c in self.setup_comps.iter_mut() {
            // the user's custom providers are shown after the built-in ones
            let pick = c.pick.clone();
            for p in c.providers.iter_mut() {
                p.chosen = p.name == pick;
            }
            for p in c.custom.iter_mut() {
                p.chosen = p.name == pick;
            }
            c.status_set = c.on && !c.pick.is_empty();
            c.status = if !c.on {
                "Off".into()
            } else if c.pick.is_empty() {
                "Choose a provider".into()
            } else {
                c.pick.clone()
            };
            c.button = if c.open { "Close".into() } else if !c.pick.is_empty() { "Change".into() } else { "Choose".into() };
        }
    }

    /// Every step of the wizard, in order, for the current mode.
    fn setup_steps(&self) -> Vec<&'static str> {
        let mode = self.setup_mode.as_str();
        let mut s = vec!["welcome", "mode", "layout", "engine"];
        if mode != "Simple" {
            s.push("comps");
        }
        s.push("look");
        if mode != "Simple" {
            s.push("privacy");
        }
        if mode == "Tinkerer" || mode == "NERD" {
            s.push("net");
        }
        if mode != "Simple" {
            s.push("mods");
        }
        s.extend(["review", "install", "done"]);
        s
    }

    fn setup_index(&self) -> usize {
        self.setup_step.min(self.setup_steps().len() - 1)
    }

    // ---- values the page reads ----

    /// Name of the current step: "welcome", "mode", "layout"... The page shows the matching block.
    pub fn setup_current(&self) -> String {
        self.setup_steps()[self.setup_index()].to_string()
    }

    /// The progress dots at the top (not counting install and done).
    pub fn setup_dots(&self) -> Vec<Dot> {
        let total = self.setup_steps().len() - 2;
        let at = self.setup_index();
        (0..total).map(|i| Dot { done: i <= at }).collect()
    }

    /// "Step 3 of 8" (empty during install and done).
    pub fn setup_step_label(&self) -> String {
        let cur = self.setup_current();
        if cur == "install" || cur == "done" {
            String::new()
        } else {
            format!("Step {} of {}", self.setup_index() + 1, self.setup_steps().len() - 2)
        }
    }

    pub fn setup_next_label(&self) -> String {
        match self.setup_current().as_str() {
            "welcome" => "Get started",
            "review" => "Install",
            "install" => "Installing…",
            "done" => "Launch Carbon",
            _ => "Continue",
        }
        .into()
    }

    /// The Continue button is disabled while installing, and on the components step until every
    /// switched-on component has a provider.
    pub fn setup_next_disabled(&self) -> bool {
        let cur = self.setup_current();
        cur == "install" || (cur == "comps" && self.setup_comps.iter().any(|c| c.on && c.pick.is_empty()))
    }

    pub fn setup_back_disabled(&self) -> bool {
        let cur = self.setup_current();
        self.setup_index() == 0 || cur == "install" || cur == "done"
    }

    /// Step "mode": the four big cards.
    pub fn setup_modes(&self) -> Vec<Choice> {
        [
            ("Simple", "Sensible defaults. About 6 steps."),
            ("Advanced", "Choose components, privacy and mods."),
            ("Tinkerer", "Adds networking. Full Carbon Config."),
            ("NERD", "Adds a config file and developer panels."),
        ]
        .iter()
        .map(|(n, d)| Choice { value: (*n).into(), name: (*n).into(), desc: (*d).into(), selected: self.setup_mode == *n })
        .collect()
    }

    /// Step "layout": vertical / horizontal cards.
    pub fn setup_layouts(&self) -> Vec<Choice> {
        [
            ("vertical", "Vertical", "Tabs in a sidebar with workspaces. The flagship layout."),
            ("horizontal", "Horizontal", "A classic tab bar along the top."),
        ]
        .iter()
        .map(|(v, n, d)| Choice { value: (*v).into(), name: (*n).into(), desc: (*d).into(), selected: self.layout == *v })
        .collect()
    }

    /// Step "engine": the browser engine cards.
    pub fn setup_backends(&self) -> Vec<Choice> {
        [("gecko", "Gecko", "Firefox-based rendering"), ("chromium", "Chromium", "Chromium-based rendering")]
            .iter()
            .map(|(v, n, d)| Choice { value: (*v).into(), name: (*n).into(), desc: (*d).into(), selected: self.setup_backend == *v })
            .collect()
    }

    /// Step "look": Theme / Accent / Density rows.
    pub fn setup_look_rows(&self) -> Vec<OptionRow> {
        vec![
            self.option_row("theme", "Theme", &["light", "dark", "system"], &self.setup_theme),
            self.option_row("accent", "Accent", &["cream", "sage", "clay"], &self.setup_accent),
            self.option_row("density", "Density", &["Compact", "Normal", "Roomy"], &self.setup_density),
        ]
    }

    /// Step "privacy" rows.
    pub fn setup_privacy_rows(&self) -> Vec<OptionRow> {
        vec![
            self.option_row("track", "Tracker blocking", &["Off", "Standard", "Strict"], &self.setup_track),
            self.option_row("cookies", "Cookies", &["Allow all", "Block third-party", "Block all"], &self.setup_cookies),
            self.option_row("https", "HTTPS-only mode", &["On", "Off"], &self.setup_https),
        ]
    }

    /// Step "net" rows.
    pub fn setup_net_rows(&self) -> Vec<OptionRow> {
        vec![
            self.option_row("proxy", "Proxy", &["None", "System", "Manual"], &self.setup_proxy),
            self.option_row("doh", "DNS over HTTPS", &["Off", "Custom"], &self.setup_doh),
        ]
    }

    pub fn setup_manual_proxy(&self) -> bool {
        self.setup_proxy == "Manual"
    }

    pub fn setup_custom_doh(&self) -> bool {
        self.setup_doh == "Custom"
    }

    pub fn setup_is_nerd(&self) -> bool {
        self.setup_mode == "NERD"
    }

    /// Step "review": the summary lines.
    pub fn setup_summary(&self) -> Vec<SummaryRow> {
        let row = |k: &str, v: String| SummaryRow { k: k.into(), v };
        let advanced = self.setup_mode != "Simple";
        let deep = self.setup_mode == "Tinkerer" || self.setup_mode == "NERD";
        let on = self.setup_comps.iter().filter(|c| c.on).count();
        let picked = self.setup_mods.iter().filter(|m| m.selected).count();
        let mut out = vec![
            row("Mode", self.setup_mode.clone()),
            row("Layout", self.layout.clone()),
            row("Engine", if self.setup_backend == "gecko" { "Gecko".into() } else { "Chromium".into() }),
            row("Search", self.engine_name_of(&self.default_engine)),
            row("Theme", format!("{} · {} · {}", self.setup_theme, self.setup_accent, self.setup_density)),
        ];
        if advanced {
            out.push(row("Components", format!("{} of {} on", on, self.setup_comps.len())));
            out.push(row("Privacy", format!("Trackers: {} · HTTPS-only {}", self.setup_track, self.setup_https)));
        }
        if deep {
            out.push(row("Network", format!("Proxy: {} · DNS over HTTPS: {}", self.setup_proxy, self.setup_doh)));
        }
        if advanced {
            out.push(row("Mods", if picked > 0 { format!("{picked} selected") } else { "None".into() }));
        }
        out
    }

    /// NERD mode: the config file shown next to the summary.
    pub fn setup_toml(&self) -> String {
        format!(
            "[browser]\nlayout = \"{}\"\nengine = \"{}\"\n\n[search]\ndefault = \"{}\"\n\n[privacy]\ntrackers = \"{}\"\nhttps_only = {}\n\n[network]\nproxy = \"{}\"\ndoh = \"{}\"",
            self.layout,
            self.setup_backend,
            self.default_engine,
            self.setup_track.to_lowercase(),
            self.setup_https == "On",
            self.setup_proxy.to_lowercase(),
            self.setup_doh.to_lowercase()
        )
    }

    pub fn install_title(&self) -> String {
        if self.install_pct >= 100 { "Finishing up".into() } else { "Installing Carbon".into() }
    }

    pub fn install_stage(&self) -> String {
        ["Downloading the engine", "Verifying checksums", "Installing components", "Applying your configuration", "Done"]
            [(self.install_pct / 25).min(4)]
        .into()
    }

    /// Width of the progress bar, as CSS (`width:40%`). Bound into a `style` attribute.
    pub fn install_bar(&self) -> String {
        format!("width:{}%", self.install_pct)
    }

    /// Small helper: builds a row of option buttons with the matching one marked.
    fn option_row(&self, key: &str, name: &str, values: &[&str], current: &str) -> OptionRow {
        OptionRow {
            key: key.into(),
            name: name.into(),
            options: values.iter().map(|v| OptionButton { name: (*v).into(), selected: *v == current }).collect(),
        }
    }

    // ---- handlers ----

    /// Continue / Get started / Install / Launch Carbon.
    pub fn setup_next(&mut self) {
        match self.setup_current().as_str() {
            "review" => {
                // start the fake install: on_tick() below moves the bar
                self.setup_step = self.setup_index() + 1;
                self.installing = true;
                self.install_pct = 0;
                self.install_ticks = 0;
            }
            "done" => {
                self.setup_step = 0;
                self.screen = "browser".into();
            }
            _ => self.setup_step = self.setup_index() + 1,
        }
        self.refresh();
    }

    /// Back button.
    pub fn setup_back(&mut self) {
        self.setup_step = self.setup_index().saturating_sub(1);
        self.refresh();
    }

    /// A mode card.
    pub fn setup_set_mode(&mut self, mode: &str) {
        self.setup_mode = mode.into();
        self.refresh();
    }

    /// A browser-engine card.
    pub fn setup_set_backend(&mut self, value: &str) {
        self.setup_backend = value.into();
        self.refresh();
    }

    /// A row of option buttons. `row` is OptionRow.key, `value` the button's text.
    pub fn setup_choose(&mut self, row: &str, value: &str) {
        match row {
            "theme" => {
                self.setup_theme = value.into();
                self.theme = if value == "light" { "light".into() } else { "dark".into() }; // "system" = dark here
            }
            "accent" => {
                self.setup_accent = value.into();
                self.accent = match value {
                    "sage" => "#9EC5B0".into(),
                    "clay" => "#D9A98B".into(),
                    _ => String::new(),
                };
            }
            "density" => {
                self.setup_density = value.into();
                let (font, radius) = match value {
                    "Compact" => (12, 8),
                    "Roomy" => (15, 18),
                    _ => (13, 12),
                };
                self.font_size = font;
                self.radius = radius;
            }
            "track" => self.setup_track = value.into(),
            "cookies" => self.setup_cookies = value.into(),
            "https" => self.setup_https = value.into(),
            "proxy" => self.setup_proxy = value.into(),
            "doh" => self.setup_doh = value.into(),
            _ => {}
        }
        self.refresh();
    }

    /// A component row's "Choose / Change / Close" button.
    pub fn setup_toggle_open(&mut self, id: &str) {
        for c in self.setup_comps.iter_mut() {
            c.open = c.id == id && !c.open;
            c.adding = false;
        }
        self.refresh();
    }

    /// An optional component's On/Off switch.
    pub fn setup_toggle_on(&mut self, id: &str) {
        for c in self.setup_comps.iter_mut() {
            if c.id == id {
                c.on = !c.on;
                c.open = c.on; // switching on opens it, off closes it
            }
        }
        self.refresh();
    }

    /// A provider button. Afterwards the next component without a choice opens by itself.
    pub fn setup_pick_provider(&mut self, comp_id: &str, name: &str) {
        for c in self.setup_comps.iter_mut() {
            if c.id == comp_id {
                c.pick = name.into();
                c.adding = false;
            }
        }
        self.open_next_unchosen();
        self.refresh();
    }

    /// Opens the first switched-on component that still has no provider (or closes all).
    fn open_next_unchosen(&mut self) {
        let next = self.setup_comps.iter().find(|c| c.on && c.pick.is_empty()).map(|c| c.id.clone());
        for c in self.setup_comps.iter_mut() {
            c.open = Some(&c.id) == next.as_ref();
        }
    }

    /// "+ Add other option": opens the little form in that row.
    pub fn setup_add_open(&mut self, id: &str) {
        for c in self.setup_comps.iter_mut() {
            c.adding = c.id == id;
        }
        self.add_name.clear();
        self.add_url.clear();
        self.add_msg.clear();
        self.refresh();
    }

    pub fn setup_add_cancel(&mut self) {
        for c in self.setup_comps.iter_mut() {
            c.adding = false;
        }
        self.refresh();
    }

    /// The form's "Add" button: stores a custom provider and picks it.
    pub fn setup_add_save(&mut self, id: &str) {
        let name = self.add_name.trim().to_string();
        let url = self.add_url.trim().to_string();
        if name.is_empty() || url.is_empty() {
            self.add_msg = "Add a name and a package ID or URL.".into();
            self.refresh();
            return;
        }
        for c in self.setup_comps.iter_mut() {
            if c.id == id {
                c.custom.push(SetupProvider { name: name.clone(), tag: "Custom".into(), desc: url.clone(), rec: String::new(), chosen: false });
                c.pick = name.clone();
                c.adding = false;
            }
        }
        self.open_next_unchosen();
        self.refresh();
    }

    /// A starter-mod card (toggles its tick).
    pub fn setup_toggle_mod(&mut self, id: &str) {
        for m in self.setup_mods.iter_mut() {
            if m.id == id {
                m.selected = !m.selected;
            }
        }
        self.refresh();
    }

    /// Called about 20 times a second by weft. Drives the fake install progress bar.
    /// Return `true` when something changed so the page redraws.
    pub fn on_tick(&mut self) -> bool {
        if !self.installing {
            return false;
        }
        self.install_ticks += 1;
        if self.install_ticks < 9 {
            return false; // ~450 ms between steps
        }
        self.install_ticks = 0;
        self.install_pct += 10;
        if self.install_pct >= 100 {
            self.install_pct = 100;
            self.installing = false;
            self.setup_step = self.setup_steps().len() - 1; // jump to "done"
        }
        true
    }

    /// Rows of the "Core components" step. Each row's `providers` list already includes the
    /// custom providers the user added, so the page only loops over one list.
    pub fn setup_comp_rows(&self) -> Vec<SetupComp> {
        self.setup_comps
            .iter()
            .map(|c| {
                let mut all: Vec<SetupProvider> = c.providers.iter().map(copy_provider).collect();
                all.extend(c.custom.iter().map(copy_provider));
                SetupComp {
                    id: c.id.clone(),
                    name: c.name.clone(),
                    desc: c.desc.clone(),
                    optional: c.optional,
                    on: c.on,
                    pick: c.pick.clone(),
                    open: c.open && c.on,
                    adding: c.adding,
                    providers: all,
                    custom: Vec::new(),
                    status: c.status.clone(),
                    status_set: c.status_set,
                    button: c.button.clone(),
                }
            })
            .collect()
    }
}

// ============================================================================================
// 11. SMALL HELPERS
// ============================================================================================

/// Turns `[("Carbon docs", "carbon.example"), ...]` into rows with a first-letter icon.
fn rows(list: &[(&str, &str)]) -> Vec<Row> {
    list.iter()
        .map(|(a, b)| Row { a: (*a).into(), b: (*b).into(), letter: a.chars().next().map(|c| c.to_string()).unwrap_or_default() })
        .collect()
}

/// Copies a tab (the structs do not derive Clone, to keep this file free of attributes).
fn copy_tab(t: &Tab) -> Tab {
    Tab {
        id: t.id,
        ws: t.ws.clone(),
        title: t.title.clone(),
        fav: t.fav.clone(),
        host: t.host.clone(),
        path: t.path.clone(),
        page: t.page.clone(),
        pinned: t.pinned,
        group: t.group.clone(),
        dim: t.dim,
        loading: t.loading,
        error: t.error,
        active: t.active,
        pre: t.pre.clone(),
    }
}

fn copy_provider(p: &SetupProvider) -> SetupProvider {
    SetupProvider { name: p.name.clone(), tag: p.tag.clone(), desc: p.desc.clone(), rec: p.rec.clone(), chosen: p.chosen }
}

/// A normal menu line.
fn item(key: &str, label: &str, hint: &str) -> MenuItem {
    MenuItem { key: key.into(), label: label.into(), hint: hint.into(), rule: false }
}

/// A divider line in the menu.
fn rule() -> MenuItem {
    MenuItem { key: String::new(), label: String::new(), hint: String::new(), rule: true }
}
