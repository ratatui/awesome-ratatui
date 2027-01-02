<!--lint disable awesome-git-repo-age-->
<!-- Generated from data/ by `cargo run --bin readme`. Edit the files there, not this one. -->

# Awesome Ratatui [![Awesome](https://awesome.re/badge-flat2.svg)](https://github.com/sindresorhus/awesome)

[<img src="https://github.com/ratatui.png" align="right" width="100">](https://ratatui.rs)

Here you will find a list of TUI crates and applications that are made for or using [Ratatui](https://github.com/ratatui/ratatui) 🐀

> [!IMPORTANT]  
> **Adding your project?**  
> Let it bake first! Projects must be at least 30 days old with commits on 5 different days, or have at least 50 stars.
> See the [contribution guidelines](contributing.md).

<!--lint disable awesome-toc-->

## Contents

- [📦 Libraries](#-libraries)
  - [🏗️ Frameworks](#%EF%B8%8F-frameworks)
  - [🧩 Widgets](#-widgets)
    - [Input, Navigation, and Layout](#input-navigation-and-layout)
    - [Charts and Data Display](#charts-and-data-display)
    - [Text, Images, and Terminals](#text-images-and-terminals)
    - [Effects, Feedback, and Overlays](#effects-feedback-and-overlays)
  - [🔧 Utilities](#-utilities)
  - [🔗 Bindings](#-bindings)
- [💻 Apps](#-apps)
  - [⌨️ Development Tools](#%EF%B8%8F-development-tools)
    - [Source Control and Collaboration](#source-control-and-collaboration)
    - [Code Search, Editing, and Review](#code-search-editing-and-review)
    - [Databases](#databases)
    - [API Clients and Proxies](#api-clients-and-proxies)
    - [Build, Packages, and Debugging](#build-packages-and-debugging)
  - [🤖 AI and Agents](#-ai-and-agents)
    - [Coding Agents](#coding-agents)
    - [Agent Sessions and Orchestration](#agent-sessions-and-orchestration)
    - [Usage and Cost Tracking](#usage-and-cost-tracking)
    - [Assistants, Chat, and Models](#assistants-chat-and-models)
  - [📁 Files, Data, and Documents](#-files-data-and-documents)
  - [🧰 Terminal Workflow](#-terminal-workflow)
  - [🌐 Networking and Internet](#-networking-and-internet)
    - [Network Operations and Infrastructure](#network-operations-and-infrastructure)
    - [Remote Access, APIs, and File Transfer](#remote-access-apis-and-file-transfer)
    - [Communications and Social](#communications-and-social)
  - [👨‍💻 System Administration](#-system-administration)
    - [Monitoring, Diagnostics, and Logs](#monitoring-diagnostics-and-logs)
    - [Containers and Orchestration](#containers-and-orchestration)
    - [OS, Storage, and Package Management](#os-storage-and-package-management)
    - [Batch, Database, and Cluster Operations](#batch-database-and-cluster-operations)
  - [🔌 Hardware and Embedded](#-hardware-and-embedded)
  - [🔐 Security and Identity](#-security-and-identity)
  - [📝 Productivity and Planning](#-productivity-and-planning)
    - [Tasks, Projects, and Calendars](#tasks-projects-and-calendars)
    - [Notes and Journaling](#notes-and-journaling)
    - [Finance and Markets](#finance-and-markets)
    - [Focus, Habits, and Time](#focus-habits-and-time)
  - [📚 Reading and Learning](#-reading-and-learning)
  - [🎵 Music and Media](#-music-and-media)
    - [Players and Streaming Clients](#players-and-streaming-clients)
    - [Audio Tools and Production](#audio-tools-and-production)
    - [Books, Video, and Creative Media](#books-video-and-creative-media)
  - [🎮 Games and Entertainment](#-games-and-entertainment)
  - [🔬 Science, Math, and Exploration](#-science-math-and-exploration)

Aside from those listed here, many other apps and libraries can be easily be found via the reverse dependencies on crates.io and GitHub:

- <https://crates.io/crates/ratatui/reverse_dependencies>
- <https://crates.io/crates/tui/reverse_dependencies>
- <https://github.com/ratatui/ratatui/network/dependents>
- <https://github.com/fdehau/tui-rs/network/dependents?package_id=UGFja2FnZS0zMjE3MzkzMDMx>

## 📦 Libraries

### 🏗️ Frameworks

- [bevy_ratatui_camera](https://github.com/cxreiff/bevy_ratatui_camera) - A bevy plugin for rendering your bevy app to the terminal using ratatui.
- [burn](https://github.com/tracel-ai/burn) - Comprehensive Deep Learning framework in Rust.
- [crepuscularity](https://github.com/softwarecorporation/crepuscularity) - One UI codebase for desktop, web, mobile, terminal, browser extensions, and embedded devices. Write React JSX or our lightweight DSL, get GPUI, Ratatui, SwiftUI, LVGL, and more. Batteries included.
- [dumo](https://github.com/iddey/dumo) - An embedded-graphics backend that is built on [mplusfonts](https://github.com/iddey/mplusfonts) and has kanji support.
- [egui-ratatui](https://github.com/gold-silver-copper/egui_ratatui) - A ratatui backend that is also an egui widget. Deploy on web with WebAssembly or ship natively with bevy, macroquad, or eframe.
- [eye-declare](https://github.com/atuinsh/eye-declare) - Declarative inline TUI rendering with Elm-style update and view, markdown, spinners, and streaming async tasks.
- [modalkit-ratatui](https://crates.io/crates/modalkit-ratatui) - Vim-style modal editing widgets for building editors and apps such as iamb.
- [mousefood](https://github.com/ratatui/mousefood) - An embedded-graphics backend for Ratatui.
- [plurimus](https://github.com/SlightlyFunnyDeal/plurimus) - A Bevy-native terminal renderer: cameras, widgets, and 2d/3d pipelines drawn to terminal cells.
- [raclettui](https://github.com/ishrut/raclettui) - A wayland layer shell window implementing the ratatui backend with cpu and wgpu rendering.
- [rat-salsa](https://github.com/thscharler/rat-salsa) - An event-queue for ratatui with tasks, timers, application events, focus handling, dialog windows.
- [ratatuefi](https://github.com/sermuns/ratatuefi) - A Ratatui backend for drawing terminal UIs in pre-boot UEFI environments.
- [ratatui-kit](https://github.com/yexiyue/ratatui-kit) - A React-style component framework for Ratatui with hooks, routing, async state, input layers, and reusable components.
- [ratatui-minecraft](https://github.com/janTatesa/ratatui-minecraft) - A Ratatui backend for rendering terminal UIs inside Minecraft via [valence-screens](https://github.com/White-145/valence-screens).
- [ratatui-uefi](https://github.com/reubeno/tui-uefi) - A Ratatui backend for drawing terminal UIs in pre-boot UEFI environments.
- [ratatui-wgpu](https://github.com/Jesterhearts/ratatui-wgpu) - A wgpu based rendering backend for ratatui.
- [ratzilla](https://github.com/ratatui/ratzilla) - Build terminal-themed web applications with Ratatui and WebAssembly.
- [rlt](https://crates.io/crates/rlt) - A universal load testing framework for Rust, with real-time tui support.
- [schemaui](https://github.com/YuniqueUnic/schemaui) - Turn JSON Schemas into TUIs and web UIs with real-time validation.
- [soft_ratatui](https://github.com/gold-silver-copper/soft_ratatui) - A software rendering backend for ratatui. No GPU required. TUI everywhere.
- [tui-react](https://crates.io/crates/tui-react) - TUI widgets using a react-like paradigm.
- [tui-realm](https://crates.io/crates/tuirealm) - A ratatui framework inspired by Elm and React.
- [webatui](https://github.com/TylerBloom/webatui) - An integration between the Yew and Ratatui crates for making TUI-themed WebAssembly webapps.
- [xnano](https://github.com/hsaeed3/xnano) - A declarative terminal framework for Python built on ratatui & ratzilla.

### 🧩 Widgets

#### Input, Navigation, and Layout

- [nucleo-picker](https://github.com/autobib/nucleo-picker) - A performant, Unicode-aware fuzzy picker.
- [rat-widget](https://crates.io/crates/rat-widget) - Widgets for data-input (text-input, date- and number-input, text-area, checkbox, choice, radiobutton, slider, calendar), structural widgets (view, split, tabbed, multi-page), a table widget for large data-sets, a file-dialog, a menubar+sub-menus, a status-bar and some more. With builtin crossterm event-handling and focus-handling.
- [ratatui-cheese](https://crates.io/crates/ratatui-cheese) - Bubbletea-inspired widgets, including spinner, help, tree, paginator, and list.
- [ratatui-comfy-tabs](https://crates.io/crates/ratatui-comfy-tabs) - A feature-rich tab navigation for TUI. Highly customizable.
- [ratatui-explorer](https://github.com/tatounee/ratatui-explorer) - A simple file-explorer library.
- [ratatui-form](https://github.com/DavidLiedle/ratatui-form) - A form library.
- [ratatui-hypertile](https://github.com/nikolic-milos/ratatui-hypertile) - Hyprland-inspired binary space partition tiling.
- [ratcn](https://crates.io/crates/ratcn) - Copyable, themeable tables, dialogs, and form controls with keyboard and mouse input.
- [ratiform](https://crates.io/crates/ratiform) - A stateful form widget with typed field identifiers, so your data model stays your own, not the library's.
- [rustubble](https://crates.io/crates/rustubble) - A collection of ready-made components.
- [scm-record](https://crates.io/crates/scm-record) - A component for interactively selecting changes to include in a commit.
- [tui-additions](https://crates.io/crates/tui-additions) - Additions to the rust tui crate.
- [tui-checkbox](https://crates.io/crates/tui-checkbox) - A customizable checkbox.
- [tui-dialog](https://crates.io/crates/tui-dialog) - A widget for entering a single line of text in a dialog.
- [tui-input](https://crates.io/crates/tui-input) - A headless input library for TUI apps.
- [tui-menu](https://github.com/shuoli84/tui-menu) - A menu component.
- [tui-prompts](https://crates.io/crates/tui-prompts) - A library for building interactive prompts.
- [tui-scrollbar](https://crates.io/crates/tui-scrollbar) - A scrollbar widget for Ratatui.
- [tui-scrollview](https://crates.io/crates/tui-scrollview) - A container that provides a scrolling view at a larger area.
- [tui-slider](https://crates.io/crates/tui-slider) - A highly customizable slider widget for both horizontal and vertical orientations.
- [tui-tabs](https://crates.io/crates/tui-tabs) - A tab navigation widget with individually bordered boxes and rounded corners.
- [tui-tree-widget](https://crates.io/crates/tui-tree-widget) - A tree view.
- [tui-widget-list](https://crates.io/crates/tui-widget-list) - A versatile list implementation.
- [tui-widgets](https://crates.io/crates/tui-widgets) - A collection of useful widgets.

#### Charts and Data Display

- [malevich](https://crates.io/crates/malevich) - A plotting widget: line, scatter, bar, histogram, heatmap, box plot, violin, and more, with automatic axes and millions of points.
- [plotters-ratatui-backend](https://github.com/SOF3/plotters-ratatui-backend) - Draws plotters charts in a Ratatui widget.
- [rataflow](https://crates.io/crates/rataflow) - Interactive node-based graph editor widgets.
- [Ratagrid](https://crates.io/crates/ratagrid) - A typed data grid with sorting, search, selection, column resizing, and client or external pagination.
- [ratatui-3d](https://crates.io/crates/ratatui-3d) - A 3D software renderer.
- [ratatui-braille-bar](https://crates.io/crates/ratatui-braille-bar) - Braille-style progress bars.
- [ratatui-fretboard](https://crates.io/crates/ratatui-fretboard) - Displays musical note positions on a fretboard.
- [ratatui-stacked-bar](https://github.com/zeqianli/ratatui-stacked-bar) - A stacked area chart.
- [ratatui-tournament](https://github.com/philipgreat/ratatui-tournament) - A widget for rendering single-elimination tournament brackets in the terminal.
- [ratatui-widgettable](https://crates.io/crates/ratatui-widgettable) - A table widget whose cells can contain arbitrary widgets.
- [ratatui-wireframe](https://crates.io/crates/ratatui-wireframe) - A widget for rendering and rotating 3D wireframe models.
- [tui-bar-graph](https://crates.io/crates/tui-bar-graph) - A bar graph widget for Ratatui.
- [tui-candlestick-chart](https://github.com/codingskynet/tui-candlestick-chart) - A candlestick chart widget.
- [tui-cards](https://crates.io/crates/tui-cards) - Widgets for displaying cards.
- [tui-equalizer](https://crates.io/crates/tui-equalizer) - An equalizer widget for Ratatui.
- [tui-globe](https://github.com/d10n/tui-globe) - A 3D globe widget rendered in the terminal with Braille characters.
- [tui-nodes](https://crates.io/crates/tui-nodes) - Visualize node graphs.
- [tui-piechart](https://crates.io/crates/tui-piechart) - A configurable, colorful piechart widget that comes in standard and high resolution.

#### Text, Images, and Terminals

- [boxmaid](https://crates.io/crates/boxmaid) - Renders Mermaid diagrams as Unicode or ASCII text with themed, scrollable Ratatui widgets.
- [edtui](https://github.com/preiter93/edtui) - A Vim-inspired terminal editor.
- [hyperrat](https://crates.io/crates/hyperrat) - Clickable terminal links.
- [ratatui-binary-data-widget](https://github.com/EdJoPaTo/ratatui-binary-data-widget) - A hex-style binary data viewer.
- [ratatui-code-editor](https://github.com/vipmax/ratatui-code-editor) - A code editor with syntax highlighting powered by tree-sitter.
- [ratatui-image](https://crates.io/crates/ratatui-image) - Displays images using Sixel graphics or Unicode half-blocks.
- [ratatui-markdown](https://github.com/celestia-island/ratatui-markdown) - A Rust library providing markdown rendering, Mermaid diagrams, syntax highlighting, collapsible JSON/TOML tree views, and a rich hybrid scroll system.
- [ratatui-textarea](https://crates.io/crates/ratatui-textarea) - A simple yet powerful editor; fork of [tui-textarea](https://crates.io/crates/tui-textarea).
- [term-rustdoc](https://github.com/zjp-CN/term-rustdoc) - A TUI for Rust docs that aims to improve the UX on tree view and generic code.
- [tui-big-text](https://crates.io/crates/tui-big-text) - Displays big text using the `font8x8` crate.
- [tui-box-text](https://crates.io/crates/tui-box-text) - Displays text surrounded by a box.
- [tui-logger](https://crates.io/crates/tui-logger) - A logger with a smart log viewer.
- [tui-qrcode](https://crates.io/crates/tui-qrcode) - A QR code widget for Ratatui.
- [tui-term](https://crates.io/crates/tui-term) - Embeds interactive terminal sessions.

#### Effects, Feedback, and Overlays

- [ratatui-comfy-toaster](https://crates.io/crates/ratatui-comfy-toaster) - An advanced toast-notification engine for terminal UI applications.
- [ratatui-splash-screen](https://github.com/orhun/ratatui-splash-screen) - Turns any image into a splash screen.
- [ratatui-toaster](https://crates.io/crates/ratatui-toaster) - An extremely lightweight toast engine.
- [throbber-widgets-tui](https://crates.io/crates/throbber-widgets-tui) - A widget that displays throbber.
- [tui-confirm-dialog](https://crates.io/crates/tui_confirm_dialog) - A confirmation dialog popup with selectable buttons.
- [tui-overlay](https://crates.io/crates/tui-overlay) - A composable overlay widget with drawers, modals, popovers, and toasts from a single configurable primitive.
- [tui-popup](https://crates.io/crates/tui-popup) - A popup component.
- [tui-rain](https://github.com/levilutz/tui-rain) - A widget to generate various rain effects.
- [tui-shader](https://crates.io/crates/tui-shader) - A widget that computes styles at runtime using GPU shaders.
- [tui-shimmer](https://github.com/vinhnx/tui-shimmer) - A shimmer text effect.
- [tui-skeleton](https://crates.io/crates/tui-skeleton) - A library of placeholder widgets that pulse, sweep, or shimmer while your content loads.
- [tui-spinner](https://github.com/sorinirimies/tui-spinner) - Customizable spinner widgets with linear, braille ring, bar, and glyph styles.

### 🔧 Utilities

- [ansi-to-tui](https://crates.io/crates/ansi-to-tui) - A library to convert ansi color coded text into `ratatui::text::Text`.
- [bevy_ratatui](https://github.com/ratatui/bevy_ratatui) - A Rust crate to use Ratatui in a Bevy App.
- [color-to-tui](https://crates.io/crates/color-to-tui) - Parse colors and convert them to `ratatui::style::Colors`.
- [detect-terminal](https://github.com/joshka/detect-terminal) - Identify the terminal, multiplexer, and likely color support from environment variables.
- [ggsci-ratatui](https://github.com/nanxstats/ggsci-rs) - Scientific and sci-fi color palettes from ggsci as Ratatui colors and styles, in truecolor or ANSI-256 mode.
- [molerat](https://github.com/orhun/molerat) - An accessibility and agentic layer for Rust UI applications, built on AccessKit.
- [opaline](https://crates.io/crates/opaline) - Token-based theme engine for Ratatui with gradients, 20 builtin themes, user theme discovery, and a reusable theme selector widget.
- [prodash](https://crates.io/crates/prodash) - A progress and dashboard library for concurrent applications.
- [ratatui-garnish](https://github.com/franklaranja/ratatui-garnish) - A powerful composition system for Ratatui widgets.
- [ratatui-input-manager](https://crates.io/crates/ratatui-input-manager) - A macro for creating declarative update handlers in Elm style apps, supporting crossterm, termion and termwiz.
- [ratatui-interact](https://github.com/Brainwires/ratatui-interact) - Interactive TUI components for Ratatui with focus management and mouse support.
- [ratatui-wasm](https://github.com/yunuservices/ratatui-wasm) - Load Ratatui widgets from WebAssembly plugins at runtime, with host-controlled capabilities and fuel and memory limits.
- [tachyonfx](https://github.com/ratatui/tachyonfx) - An animation and visual-effects library for Ratatui applications.
- [taria-ratatui](https://crates.io/crates/taria-ratatui) - Publish your app's widget tree, focus and available actions so AI agents can drive it over MCP instead of scraping the screen.
- [terminput](https://crates.io/crates/terminput) - An abstraction over various backends that provide input events.
- [termprofile](https://github.com/aschey/termprofile) - Detect and handle terminal color/styling support. Supports converting Ratatui color and style objects.
- [tui-markdown](https://github.com/joshka/tui-markdown) - Converts Markdown into Ratatui text.
- [tui-pantry](https://crates.io/crates/tui-pantry) - Component-driven development tool for ratatui widgets, similar to Storybook.
- [tui-syntax-highlight](https://github.com/aschey/tui-syntax-highlight) - Syntax highlighting for code blocks.

### 🔗 Bindings

- [ex_ratatui](https://github.com/mcass19/ex_ratatui) - Elixir bindings for ratatui.
- [jatatui](https://github.com/oyvindberg/jatatui) - A Java port of ratatui.
- [pyratatui](https://github.com/programmersd21/pyratatui) - Python bindings for Ratatui, implemented in Rust with PyO3.
- [ratatui-ffi](https://github.com/holo-q/ratatui-ffi) - Foreign Function Interface bindings for Ratatui.
- [ratatui-go](https://github.com/holo-q/ratatui-go) - Go bindings for ratatui.
- [ratatui-py](https://github.com/holo-q/ratatui-py) - Python bindings for ratatui.
- [ratatui-ts](https://github.com/holo-q/ratatui-ts) - TypeScript bindings for ratatui.
- [Ratatui.cs](https://github.com/holo-q/Ratatui.cs) - C# bindings for ratatui.
- [ratatui_ruby](https://sr.ht/~kerrick/ratatui_ruby/) - Ruby bindings for ratatui.

## 💻 Apps

### ⌨️ Development Tools

#### Source Control and Collaboration

- [actions-tui](https://github.com/MacHatter1/actions-tui) - A pure-Rust TUI for GitHub Actions with automatic first-error jumping, a live Gantt waterfall, foldable log groups, and draggable panels.
- [blippy](https://github.com/AksharP5/blippy) - A keyboard-first TUI for GitHub issues and pull requests.
- [clove](https://github.com/pierre-borckmans/clove) - Copy-on-write Git worktrees with dependencies preinstalled.
- [ComfyGit](https://github.com/comfy-home/ComfyGit) - All-In-One: Centralised multi-project management, Changelog generator, Version bumper & CLI tool introducing a new ComfyGitFlow.
- [deadbranch](https://github.com/armgabrielyan/deadbranch) - A TUI for cleaning stale Git branches safely.
- [diffler](https://github.com/matheusfillipe/diffler) - A magit-style git TUI where you stage, review pull requests and CI, and leave comments in the diff for your coding agent to answer.
- [drydock](https://github.com/yetidevworks/drydock) - A live dashboard for a fleet of Git repos, showing what's uncommitted, unpushed, and unreleased across all of them.
- [Forge TUI](https://github.com/creature-studio/forge) - Terminal file manager, Git client, code search, and integrated terminal with mouse and keyboard support.
- [forgetop](https://github.com/magna-nz/forgetop) - Pull requests, work items, and CI pipelines from GitHub, GitLab, Azure DevOps, Bitbucket, Linear, and Jira in one queue.
- [ghgrab](https://github.com/abhixdd/ghgrab) - Browses and downloads files from GitHub, GitLab, and Codeberg repositories.
- [giff](https://github.com/bahdotsh/giff) - A TUI for Git diffs with interactive rebase support.
- [gimoji](https://github.com/zeenix/gimoji) - Makes it easy to add emojis to your Git commit messages.
- [git-barber](https://github.com/rekurt/git-barber) - A TUI for cleaning up merged Git branches, including squash and rebase merges.
- [git-mq](https://github.com/stefanpenner/git-mq) - Local PRs, stacked worktrees and a merge queue in Git refs.
- [git-plumber](https://github.com/ejiektpobehuk/git-plumber) - Explores Git internals.
- [git-time-machine](https://github.com/dinakars777/git-time-machine) - Visual Git reflog TUI for undoing Git mistakes.
- [gitoui](https://github.com/NayJi7/gitoui) - Git client with a rich commit graph.
- [gitpane](https://github.com/affromero/gitpane) - Multi-repo Git dashboard.
- [Gitside](https://github.com/dev-bhaskar8/gitside) - A responsive, mouse-friendly Git source-control TUI for full terminals and narrow tmux panes.
- [gitty](https://github.com/VedangP57/gitty) - A terminal Git client with the GitHub Desktop experience: history, line staging, fetch, pull and push.
- [gitui](https://github.com/gitui-org/gitui) - Terminal UI for Git.
- [gitv](https://github.com/jayanaxhf/gitv) - A beautiful, feature-rich and performant terminal client for GitHub issues.
- [gitwig](https://github.com/tareqmy/gitwig) - Fast, keyboard-driven multi-repo Git client.
- [glab-tui](https://github.com/rcieri/glab-tui) - A TUI for GitLab and GitHub built on top of glab and gh to manage issues, merge/pull requests, pipelines, and releases.
- [glim](https://github.com/junkdog/glim) - Monitor GitLab continuous integration and delivery pipelines and projects.
- [gwm](https://github.com/kbrdn1/gwm-cli) - A Git worktree manager: CLI and TUI in one binary, native libgit2, per-repo declarative bootstrap, and AI agent session tracking.
- [Invocra](https://github.com/dsszs3333/invocra) - A terminal dashboard for GitLab CI across projects and servers, with per-project branch selection, searchable logs, and job actions.
- [jjfx](https://github.com/Jarvvski/jjfx) - Jujutsu workspace manager that also drives coding agents.
- [jk](https://github.com/joshka/jk) - Log-first interface for Jujutsu.
- [keifu](https://github.com/trasta298/keifu) - Git commit graph navigator.
- [lazydiff](https://github.com/Ataraxy-Labs/lazydiff) - Git diff reviewer with annotations for coding agents.
- [lazyjj](https://github.com/Cretezy/lazyjj) - A TUI for the Jujutsu version-control system.
- [Livediff](https://github.com/SoCkEt7/Livediff) - Real-time terminal file diff monitoring TUI.
- [lumen](https://github.com/jnsahaj/lumen) - Git diff viewer with AI-generated commit messages and change summaries.
- [oyui](https://github.com/emilien-jegou/oyui) - Merge tool and interactive diff editor for Jujutsu and Git.
- [quinjet](https://github.com/pulkitxm/quinjet) - Keyboard-first Git source control with syntax-highlighted diffs.
- [Rivet Git](https://github.com/ririv/rvgit) - A terminal dashboard for multiple Git repositories that lets you search and run the Git actions available for the selected repo.
- [rootle](https://github.com/rootledev/rootle) - A modal TUI for browsing GitHub and other source-control services with column views and syntax-highlighted previews.
- [runline](https://github.com/programmersd21/runline) - A keyboard-first terminal client for watching and acting on GitHub Actions runs.
- [serie](https://github.com/lusingander/serie) - A rich Git commit graph in your terminal.
- [tuitree](https://github.com/8thlyr/tuitree) - A dashboard for Git worktrees and their GitHub PRs, built for running several coding agents in parallel.
- [whathaveidone](https://github.com/heroheman/whathaveidone) - Summarizes your Git history for daily standups.
- [wrkflw](https://github.com/bahdotsh/wrkflw) - A TUI for validating and executing GitHub Actions workflows locally.

#### Code Search, Editing, and Review

- [blogr](https://github.com/bahdotsh/blogr) - A terminal-based static site generator with a TUI editor for writing blog posts.
- [blur](https://github.com/castlesp5/blur) - A Vim-inspired terminal text editor written in Rust.
- [codemark](https://github.com/DanielCardonaRojas/codemark) - A semantic code bookmarking system for humans and agents.
- [croft](https://github.com/vitali87/croft) - VS Code-style editor.
- [declutter](https://github.com/NikolajMosbaek/declutter-diff) - A diff viewer for reviewing AI-written code that hides comments, tests, imports, logging and formatting changes with one key each.
- [drift](https://github.com/tothalex/drift) - Reviews your working changes like a pull request.
- [fresh](https://github.com/sinelaw/fresh) - Terminal IDE and text editor that is fast and easy to pick up.
- [igrep](https://github.com/konradsz/igrep) - Interactive Grep.
- [image-auditor](https://github.com/0franco/image-auditor) - A TUI for finding and fixing website image-performance issues such as layout shifts, lazy loading, WebP, and responsive images.
- [lazyide](https://github.com/TysonLabs/lazyide) - IDE-style editor that works over SSH.
- [lingora-tui](https://github.com/nigeleke/lingora) - Browse, compare and validate Fluent i18n files.
- [Lumiere](https://github.com/aduverger/lumiere) - Review diffs in the terminal, comment on any line, and discuss changes with your coding agent right inside the diff.
- [Mitos](https://github.com/mitos-editor/mitos) - A selection-first modal text editor with multiple selections, built-in language server support, and Tree-sitter syntax highlighting.
- [omnidiff](https://github.com/ivankovic/omnidiff) - Fast and accurate diffing tool.
- [oyo](https://github.com/ahkohd/oyo) - Code review tool.
- [plannotator-tui](https://github.com/plannotator/plannotator-tui) - Annotates Markdown or diffs and sends review feedback.
- [regect](https://github.com/kloki/regect) - A regex101 like tool for the cli.
- [regexplain](https://github.com/kapilpokhrel/regexplain) - Explains and visualizes regular expressions.
- [repgrep](https://github.com/acheronfail/repgrep) - An interactive replacer for ripgrep that makes it easy to find and replace across files on the command line.
- [rgx](https://github.com/brevity1swos/rgx) - A terminal regex debugger with real-time matching, 3 engines, capture group highlighting, replace mode, and plain-English explanations.
- [runyte](https://github.com/runyte/runyte) - Terminal workspace built around a modal text editor.
- [Rustlens](https://github.com/yashksaini-coder/Rustlens) - A TUI Rust codebase inspector to browse functions, structs, enums, traits, and more.
- [scooter](https://github.com/thomasschafer/scooter) - Interactive find and replace in the terminal.
- [Serpl](https://github.com/yassinebridi/serpl) - A simple terminal UI for search and replace, ala VS Code.
- [termi](https://github.com/tuna4ll/termi) - A modal terminal code editor.
- [termide](https://github.com/termide/termide) - Terminal workspace with an LSP-aware editor and file manager.
- [tuicr](https://github.com/agavra/tuicr) - Code review tool with Vim keybindings.
- [VLE](https://github.com/tuffy/vle) - A lightweight text editor.
- [ygrep](https://github.com/yetidevworks/ygrep) - A fast, local, indexed code-search tool with a TUI for AI coding assistants.

#### Databases

- [datafusion-dft](https://github.com/datafusion-contrib/datafusion-dft) - Batteries-included CLI, TUI, and server for Apache DataFusion.
- [datarig](https://github.com/DokaDev/datarig) - Keyboard-first client and SQL editor for Postgres, MySQL, SQLite and SQL Server.
- [pgterm](https://github.com/pgrundev/pgterm) - An htop-style monitor for multiple PostgreSQL databases, with diagnostics, SQL editor and data browser.
- [rainfrog](https://github.com/achristmascarl/rainfrog) - A database management TUI for Postgres.
- [sabiql](https://github.com/riii111/sabiql) - Fast, driverless, Vim-first database TUI with safe editing and ER diagrams.
- [sqv](https://github.com/mendrik-private/sqv) - Keyboard-first SQLite viewer and editor with foreign-key navigation, filters and export.
- [tongo](https://github.com/drewzemke/tongo) - A TUI for MongoDB.
- [tsql](https://github.com/fcoury/tsql) - Vim-style PostgreSQL and MongoDB client with completion, inline editing and a notebook workspace.

#### API Clients and Proxies

- [ATAC](https://github.com/Julien-cpsn/ATAC) - A feature-full TUI API client for your terminal.
- [oha](https://github.com/hatoo/oha) - An HTTP load generator with a real-time terminal UI.
- [openapi-tui](https://github.com/zaghaghi/openapi-tui) - A terminal UI for browsing and calling APIs from OpenAPI specifications.
- [proxelar](https://github.com/emanuele-em/proxelar) - Scriptable HTTP proxy for intercepting, replaying and rewriting traffic.
- [wireman](https://github.com/preiter93/wireman) - A terminal client for calling gRPC services.

#### Build, Packages, and Debugging

- [agx](https://github.com/brevity1swos/agx) - A step-through debugger for AI agent execution traces.
- [BugStalker](https://github.com/godzie44/BugStalker) - Modern rust debugger for Linux x86-64.
- [cargo-seek](https://github.com/tareqimbasher/cargo-seek) - Searches, adds and installs cargo crates.
- [cargo-selector](https://github.com/lusingander/cargo-selector) - Cargo subcommand to select and execute binary/example targets.
- [cargo-tree-tui](https://github.com/orhun/cargo-tree-tui) - Interactive tree view of your Rust dependency graph.
- [console](https://github.com/tokio-rs/console) - Debugger for async Rust programs built on Tokio.
- [crates-tui](https://github.com/ratatui/crates-tui) - Explores crates.io.
- [debug-tui](https://github.com/dantleech/debug-tui) - Interactive PHP step debugger.
- [depot-rs](https://github.com/quietpigeon/depot-rs) - A TUI for managing crates.
- [deputui](https://github.com/twiddler/deputui) - Review and install JavaScript package updates from npm.
- [desed](https://github.com/SoptikHa2/desed) - Debugging tool for sed scripts.
- [dtui](https://github.com/Troels51/dtui) - Inspects D-Bus system and session state.
- [envx](https://github.com/mikeleppane/envx) - Environment variable manager for developers, featuring an intuitive TUI.
- [flamelens](https://github.com/YS-L/flamelens) - Flamegraph viewer.
- [get_blessed_rs](https://github.com/josueBarretogit/get_blessed_rs) - Get the best crates for your rust projects, curated by blessed.rs.
- [heretek](https://github.com/wcampbell0x2a/heretek) - GDB dashboard for reverse engineering.
- [HexPatch](https://github.com/Etto48/HexPatch) - Binary patcher and hex editor.
- [hotpath-rs](https://github.com/hotpath-rs/hotpath) - A Rust profiler for CPU, memory, async, SQL, I/O, and lock contention with a live TUI dashboard.
- [hud](https://github.com/cong-or/hud) - eBPF tool for finding code that blocks Tokio workers.
- [Maelstrom](https://github.com/maelstrom-software/maelstrom) - A fast test runner that runs every test in its own container locally or distributed.
- [ratifact](https://github.com/adolfousier/ratifact) - Track and manage build artifacts from multiple programming languages.
- [raygun](https://github.com/yetidevworks/raygun) - A terminal-based receiver for Spatie's Ray debugger, compatible with the Ray HTTP protocol used by PHP, Laravel, and Grav.
- [strace-tui](https://github.com/Rodrigodd/strace-tui) - Explores strace output.
- [Surfpool](https://github.com/solana-foundation/surfpool) - A local-first Solana development environment with mainnet state, infrastructure as code and transaction debugging.
- [TaskUI](https://github.com/thmshmm/taskui) - Simple Terminal UI for Task / taskfile.dev.
- [therapist](https://github.com/M-Komorek/therapist) - A lightweight TUI log viewer for multi-GB files with vim keys, grep tabs and phrase highlights.
- [tracexec](https://github.com/kxxt/tracexec) - A terminal tool for tracing which programs and commands are executed.
- [zch](https://github.com/prsweet/zch) - A competitive programming dashboard that runs Codeforces samples with diffs and submits from the terminal.

### 🤖 AI and Agents

#### Coding Agents

- [alter-zero](https://github.com/linuztx/alter-zero) - A lightweight agent harness for coding and security work.
- [cc-code](https://github.com/cc-claws/cc-code) - Fast, lightweight Claude Code alternative built in Rust with Ratatui TUI, ACP protocol support, and multi-model compatibility.
- [claude-code-rust](https://github.com/srothgan/claude-code-rust) - A native terminal interface for Claude Code that renders inline into the terminal's scrollback.
- [claurst](https://github.com/Kuberwastaken/claurst) - A Rust coding agent.
- [Codewhale](https://github.com/codewhale-hq/Codewhale) - A Rust coding agent for the terminal, web, and desktop with multi-agent fleets.
- [codex](https://github.com/openai/codex) - OpenAI's terminal-based coding agent.
- [Elpis](https://github.com/MasihMoafi/Elpis) - A Linux coding agent based on Codex that lets you inspect and exclude individual instruction files before sending a prompt.
- [grok-build](https://github.com/xai-org/grok-build) - A full-screen, mouse-interactive coding agent harness.
- [jcode](https://github.com/1jehuang/jcode) - A high-performance coding agent harness built for heavy multi-agent workflows.
- [kwaak](https://github.com/bosun-ai/kwaak) - Runs teams of AI agents to burn through tech debt.
- [localix-cli](https://github.com/localixai/localix-cli) - A lightweight coding agent for the terminal, editor, and CI.
- [Martty](https://github.com/openma-ai/Martty) - An extensible Rust/ratatui terminal client for DeepSeek Harness and ACP-compatible coding agents, with plugins, tools, subagents, and durable sessions.
- [Nexus Code](https://github.com/mikeholownych/nexus-code) - An AI coding agent that lets you review individual edits and steer the agent as it works.
- [Open Max](https://github.com/Max17190/open-max) - A minimal, high-performance Rust agent harness that runs in your terminal and can write a tool and call it on its very next step.
- [OpenBitFun](https://github.com/openBitFun/OpenBitFun) - An open-source desktop workspace for general-purpose AI agents.
- [opencrabs](https://github.com/opencrabs/opencrabs) - An all-in-one AI agent for the terminal with TUI, CLI, and daemon modes.
- [orbit-cli](https://github.com/dwaddle/orbit-cli) - An autonomous AI coding agent and Model Context Protocol (MCP) client powered by OpenRouter, featuring a split-pane TUI, Vim modal editing, AST compile guards, and multi-agent DAG workflows.
- [ploke](https://github.com/josephleblanc/ploke) - AI collaboration on code using retrieval-augmented generation.
- [Reformed Agent](https://github.com/yungSNAT/reformed-agent) - A Rust port of Hermes Agent that runs without Python or Node.js, with a terminal UI, a chat platform gateway, skills and subagents.
- [risso](https://github.com/echoVic/risso) - A DeepSeek-native coding agent.
- [SakanaCode](https://github.com/SakanaAI/SakanaCode) - An extensible open-source coding agent from Sakana AI.
- [shai](https://github.com/ovh/shai) - A coding agent that acts as a pair programming buddy.
- [Stakpak](https://github.com/stakpak/agent) - AI DevOps agent to help you secure, deploy, and maintain production-ready infrastructure.
- [steer](https://github.com/BrendanGraham14/steer) - A coding agent with a Ratatui front end and a multi-provider agent core.
- [SynapsCLI](https://github.com/HaseebKhalid1507/SynapsCLI) - Lightning fast terminal native agent harness with tools, extensions and subagents. 15MB, 2ms boot.
- [terminal](https://github.com/browser-use/terminal) - An agent-driven interface for getting browser tasks done.
- [vibex](https://github.com/vibex-ai/vibex) - An agent workspace spanning terminal, desktop, and mobile.
- [VT Code](https://github.com/vinhnx/vtcode) - An open-source Rust coding agent for the terminal.
- [whycodes](https://github.com/whycorporation/whycodes) - A fast, provider-independent AI coding agent for the terminal that works with hosted APIs, local models, or any OpenAI-compatible endpoint.
- [wryme](https://github.com/adiled/wryme) - That calm window where agents come to meet you, as a TUI and desktop app.
- [zeph](https://github.com/bug-ops/zeph) - A memory-first AI agent that runs on local or hosted models.

#### Agent Sessions and Orchestration

- [abtop](https://github.com/graykode/abtop) - An htop-style monitor for Claude Code and Codex CLI sessions, tokens and context.
- [agent-console](https://github.com/buhuipao/agent-console) - A local dashboard for Codex and Claude Code.
- [agent-monitor](https://github.com/danielfnfaria/agent-manager) - A read-only terminal monitor for running AI coding agents (Claude Code, Antigravity CLI, and OpenCode) with live sub-agent trees and animated pixel-art mascots.
- [amtr](https://github.com/arian-shamaei/anthropometer) - A btop-style TUI that renders a Claude Code session's live context window as a memory map, with tool and file traffic, cache economics, and a compiled PDF report.
- [bosun](https://github.com/yetidevworks/bosun) - A tmux-native TUI for orchestrating AI coding agent sessions (Claude Code, Codex) with live previews and per-session state.
- [bridle](https://github.com/neiii/bridle) - A config manager for agent harnesses like Claude Code and Goose.
- [claudash](https://github.com/jguajardo/claudash) - The control room for Claude Code.
- [claude-tmux](https://github.com/nielsgroen/claude-tmux) - A tmux popup for managing Claude Code sessions.
- [claudectl](https://github.com/mercurialsolo/claudectl) - Mission control for multiple Claude Code sessions with live dashboard, cost tracking, and budget enforcement.
- [coven](https://github.com/OpenCoven/coven) - Local-first runtime and TUI for running Codex, Claude Code, and other coding agents as project-scoped PTY sessions.
- [crmux](https://github.com/maedana/crmux) - A TUI viewer for monitoring and managing multiple Claude Code sessions in tmux.
- [dot-agent-deck](https://github.com/vfarcic/dot-agent-deck) - Runs Claude Code, Codex, and OpenCode agents in parallel.
- [fast-resume](https://github.com/angristan/fast-resume) - Search and resume past coding agent sessions.
- [herdr](https://github.com/herdrdev/herdr) - A runtime and multiplexer for running and supervising terminal coding agents.
- [herdr-board](https://github.com/nelsonPires5/herdr-board) - A Kanban board whose cards dispatch prompts to AI agents.
- [herdr-reviewr](https://github.com/persiyanov/herdr-reviewr) - A code-review pane for coding agents.
- [herdr-sidebar](https://github.com/alexarthurs/herdr-sidebar) - A file explorer and Git source control sidebar plugin for herdr.
- [ilmari](https://github.com/bnomei/ilmari) - A tmux popup dashboard for monitoring AI coding agents.
- [iris](https://github.com/itzenata/iris-tui) - Live supervisor for every active Claude Code session - status, tokens, estimated cost, and one-pane approval of tool calls.
- [LangSpan](https://github.com/Langspan/LangSpan.dev) - A terminal interface for coordinating Claude Code and Codex agents in one Git checkout.
- [luvus](https://github.com/RizRiyz/luvus) - A mission control dashboard for AI agents.
- [maka](https://github.com/apache/maka) - An agent workspace that keeps a complete record of agent sessions.
- [Orchbee](https://github.com/i-need-token/orchbee) - Runs many coding agents in one persistent session and shows which one is waiting for you, in the terminal or in a desktop window.
- [partly-claudy](https://github.com/taho-inc/partly-claudy) - Terminal view of Claude status page (status.claude.com).
- [pixtuoid](https://github.com/pixtuoid/pixtuoid) - Live pixel-art office for AI coding agents.
- [Reeve](https://github.com/Dancode-188/reeve) - A terminal cockpit for AI agents: watch a run live, score it, and step in when it goes sideways.
- [savras](https://github.com/Marijusaj/savras) - A side panel that sees every Claude Code session you have running: which are waiting on you, working, or done, with their PRs and context used.
- [swarmy](https://github.com/koorchik/swarmy) - A live dashboard for Claude Code, Codex and Antigravity agents: every agent and subagent, the ones waiting for input, spend at API prices and weekly limits per project.
- [tapin](https://github.com/Thevi99/tapin) - An inbox for your AI coding agents (Claude Code, Codex): approve requests, answer questions, and jump to the agent's pane.
- [thurbox](https://github.com/Thurbeen/thurbox) - A TUI orchestrator for running multiple AI coding agents (Claude Code, Codex, and others) in persistent tmux sessions.
- [voff](https://github.com/orhun/voff) - A workflow builder for coding agents with coordinated teams, parallel task execution, and live workflow monitoring.
- [zoetrope](https://github.com/furkankly/zoetrope) - Watches a Claude Code or Codex session as a live flow graph.

#### Usage and Cost Tracking

- [agenttrace](https://github.com/luoyuctl/agenttrace) - Audits AI coding agent sessions for cost, tokens, latency, and failures.
- [cctrail](https://github.com/vladkens/cctrail) - Active time, tokens and estimated cost per project from the local history of Claude Code, Codex, pi and other coding agents.
- [clauth](https://github.com/uwuclxdy/clauth) - A Claude Code multi-account manager and usage monitor.
- [LimitDeck](https://github.com/rockythink/limitdeck) - A compact, privacy-safe terminal dashboard for AI coding subscription limits.
- [llmtrim](https://github.com/fkiene/llmtrim) - A local proxy that compresses large-language-model API requests to reduce token costs, with a dashboard for per-source costs and context usage.
- [opencode stats](https://github.com/Cateds/opencode-stats) - A terminal dashboard for OpenCode usage statistics and cost breakdowns.
- [token-monitor](https://github.com/xzy9565/token-monitor) - Terminal dashboard and rate-limit scheduler for AI coding subscriptions and token ledgers.
- [toktop](https://github.com/htin1/toktop) - A terminal dashboard for monitoring OpenAI and Anthropic token usage and costs.
- [toktrack](https://github.com/mag123c/toktrack) - A token and cost tracker for LLM usage such as Claude Code.

#### Assistants, Chat, and Models

- [Borg](https://github.com/adelphidata/borg) - A security-first personal AI assistant with a Ratatui chat TUI, long-term memory, scheduled tasks, and a self-healing daemon.
- [code2prompt](https://github.com/mufeedvh/code2prompt) - Turns a codebase into a single LLM prompt with a source tree, templates and token counting, as a CLI and TUI.
- [commandOK](https://github.com/64bit/commandOK) - A Spotlight-like terminal command generator powered by major large-language-model providers.
- [gmsg](https://github.com/olorikendrick/gmsg) - Generate, edit, and commit AI-powered Git commit messages from a single TUI.
- [hedos](https://github.com/theiskaa/hedos) - A terminal shelf for the local AI models already on your machine, with a built-in OpenAI-compatible gateway.
- [llm-visuals](https://github.com/DingoOz/llm-visuals) - A live truecolor dashboard for a local LLM: tokens per second, GPUs, context and mixture-of-experts routing.
- [llmrace](https://github.com/dfbustosus/llmrace) - Races cloud and local LLMs head-to-head, comparing latency, throughput and cost live, with statistical regression checks for CI.
- [mindfork](https://github.com/vshylov/mindfork-rs) - A terminal AI chat with a memory and a self-model, on local models through llama.cpp or Ollama, or in the cloud.
- [mlxtop](https://github.com/maximpri/mlxtop) - A top for local LLM engines like Ollama, llama.cpp, vLLM and MLX, showing memory, GPU and tokens per second with a diagnosis of what slows the model.
- [models](https://github.com/reyamira/models) - A TUI for browsing AI models, benchmarks, and coding agents.
- [nereid](https://github.com/bnomei/nereid) - Create and explore Mermaid diagrams with AI agents through a terminal UI and Model Context Protocol server.
- [Oatmeal](https://github.com/dustinblackman/oatmeal) - Terminal UI to chat with large language models (LLM) using different model backends, and integrations with your favourite editors!
- [patent](https://github.com/r14dd/patent) - A prior-art search for developer-tool ideas with an AI-generated verdict.
- [Proqi](https://github.com/oborchers/proqi) - A terminal-native prompt composer for developers working with coding agents.
- [raymon](https://github.com/bnomei/raymon) - A terminal UI and Model Context Protocol (MCP) server for receiving and searching Ray-style debug logs.
- [sbx-rust-tui](https://github.com/CamielYang/sbx-rust-tui) - A TUI for easily managing Docker Sandboxes and sandbox secrets.
- [tenere](https://github.com/pythops/tenere) - A terminal chat interface for large language models, written in Rust.
- [Tree Ring Memory](https://github.com/TerminallyLazy/Tree-Ring-Memory) - A local-first memory system for AI agents with SQLite full-text search, auditing, forgetting, consolidation, and a Ratatui operator console.

### 📁 Files, Data, and Documents

- [binsider](https://github.com/orhun/binsider) - A TUI for analyzing binary files.
- [Borg Commander](https://github.com/0xcd21h/borg-commander) - Two-panel file manager with a built-in shell, plus Docker, process, network and startup views, linked remote machines, and MCP access for AI agents.
- [carrel](https://github.com/VaHughes/carrel) - A markdown reader with a file-list home screen, clickable links and folding, and search that survives resize.
- [columbus](https://github.com/sivaprakashkrp/columbus) - A GUI-like TUI file explorer.
- [comhad](https://github.com/Eoin-McMahon/Comhad) - A ranger-style terminal browser for S3, with previews, background transfers, and non-destructive sync.
- [csvlens](https://github.com/YS-L/csvlens) - Command line csv viewer.
- [datui](https://github.com/derekwisong/datui) - Browse, query, and analyze Parquet, CSV, and SQLite in your terminal, including partitioned Parquet on S3.
- [ddv](https://github.com/lusingander/ddv) - Terminal DynamoDB viewer.
- [dead-ringer](https://github.com/ztroop/dead-ringer) - A binary diff tool for comparing files in hexadecimal and ASCII.
- [doxx](https://github.com/bgreenwell/doxx) - Document viewer for Microsoft Word files.
- [edamame](https://github.com/mijowi/edamame) - A Terminal Markdown editor that stays rendered while you edit.
- [elio](https://github.com/elio-fm/elio) - Snappy, batteries-included file manager.
- [ff](https://github.com/anthonyamaro15/file-finder-rust) - A terminal file finder.
- [FileSSH](https://github.com/JayanAXHF/filessh) - A TUI-based file explorer for remote servers.
- [FileView](https://github.com/Hiro-Chiba/fileview) - A terminal file browser with image previews, Git status, search, and an MCP server.
- [fist](https://github.com/Squirreljetpack/fist) - File manager with extensive capabilities, efficient navigation and a focused design. Views for different things like directory lists, history, and remote filesystems, rich previews, contextual menu, composable & configurable philosophy, and more.
- [flerp](https://github.com/Huseynteymurzade28/flerp) - A TUI for exploring and analyzing text files, PDFs and images.
- [fontfor](https://github.com/7sDream/fontfor) - Finds fonts that can display a character and previews them.
- [gdirect](https://github.com/mizorewww/gdirect) - A resumable Google Drive browser with an rclone mount.
- [hazelnut](https://github.com/ricardodantas/hazelnut) - Automated file organizer inspired by Hazel.
- [heh](https://github.com/ndd7xv/heh) - Hex editor that edits by the nibble.
- [hexhog](https://github.com/DVDTSB/hexhog) - TUI Hex Editor/Viewer.
- [joshuto](https://github.com/kamiyaa/joshuto) - Ranger-like terminal file manager written in Rust.
- [kdvc](https://github.com/sylvainmetayer/kdrive-version-cleaner) - Shows the space used by old file versions on Infomaniak kDrive, then deletes them by rule after a preview (interface in French).
- [leaf](https://github.com/RivoLink/leaf) - Markdown previewer with a GUI-like experience.
- [leaves](https://github.com/patonw/leaves) - Disk usage visualizer.
- [lstr](https://github.com/bgreenwell/lstr) - Fast, minimalist directory tree viewer.
- [mandible](https://github.com/AS-FOSS/mandible) - Universal manual viewer for CLI tools.
- [md-tui](https://github.com/henriklovhaug/md-tui) - Markdown renderer in the terminal.
- [mdfried](https://github.com/benjajaja/mdfried) - Markdown viewer that renders images and big headers.
- [Monospace](https://github.com/andresmoschini/monospace) - Interactive editor for ASCII and Unicode diagrams with boxes, lines, labels, and self-routing connectors.
- [nfd2nfc](https://github.com/elgar328/nfd2nfc) - A macOS background service and TUI that converts NFD filenames to NFC in watched folders.
- [nix-melt](https://github.com/nix-community/nix-melt) - Ranger-like viewer for Nix flake.lock files.
- [norte](https://github.com/compilando/norte) - Two-pane file manager on one Rust core: terminal, native window, CLI and MCP server for AI agents with scoped permissions.
- [nothing-less](https://github.com/mpryor/nothing-less) - Pager with advanced tabular data support.
- [otree](https://github.com/fioncat/otree) - A command line tool to view objects (JSON/YAML/TOML) in TUI tree widget.
- [projclean](https://github.com/sigoden/projclean) - Cleanup tool for project dependencies and build artifacts.
- [Pure](https://github.com/roblillack/pure) - A word processor for Markdown, AsciiDoc, and HTML files that only rewrites the parts you edit.
- [rada](https://github.com/FormikaDesk/rada-fm) - A terminal file manager that shows a plan before every operation, with a journal, undo and crash recovery.
- [rat-commander](https://github.com/dividebysandwich/rat-commander) - A fully-featured modern spiritual successor to Midnight-Commander with truecolor support and built-in process- and disk-explorer.
- [rdn](https://github.com/apatrushev/rdn) - Rust port of well known old Dos Navigator.
- [Rust Commander](https://github.com/hbbio/rc) - Dual-pane file manager with Midnight Commander keys, live directory updates and read-only SFTP browsing.
- [rustfm](https://github.com/CanReader/rustfm) - Terminal file manager with a sidebar, multiple panels, live preview, and a task queue for file operations.
- [sheetsui](https://github.com/zaphar/sheetsui) - A terminal based spreadsheet application.
- [stu](https://github.com/lusingander/stu) - A TUI for AWS S3.
- [tabiew](https://github.com/shshemi/tabiew) - A lightweight TUI app to view and query CSV files.
- [tdf](https://github.com/itsjunetime/tdf) - PDF viewer.
- [Texo](https://github.com/hexaquarks/texo) - A LaTeX resume editor with live PDF preview and optional AI assistance.
- [traceview](https://github.com/javaLux/traceview) - Tracing and viewing your files and resource landscape.
- [treemd](https://github.com/Epistates/treemd) - Markdown viewer that browses documents by outline.
- [TSHTS](https://github.com/SamuelSchlesinger/tshts) - A terminal based spreadsheet application.
- [twig](https://github.com/workdone0/twig) - JSON and YAML viewer for large files.
- [vib](https://github.com/ayanchavand/vib) - A terminal file browser with LocalSend built in, for managing, organizing and transferring files across devices.
- [wiper](https://github.com/ikebastuz/wiper) - Disk space analyzer and cleanup tool.
- [xan](https://github.com/medialab/xan) - A terminal tool for processing CSV files.
- [xleak](https://github.com/bgreenwell/xleak) - Excel viewer with search and formula display.
- [xplr](https://github.com/sayanarijit/xplr) - Hackable, minimal, and fast TUI file explorer.
- [Xylem](https://github.com/andrelnfernandes/xylem) - An XTree/ZTreeWin-style file manager with a directory tree, tagging, batch operations, a built-in terminal and Git.
- [Yazi](https://github.com/sxyazi/yazi) - Blazing fast terminal file manager written in Rust, based on async I/O.

### 🧰 Terminal Workflow

- [absorb](https://github.com/kloki/absorb) - Quickly read a file without moving your eyes.
- [alman](https://github.com/vaibhav-mattoo/alman) - Smart alias manager for shell aliases.
- [amoxide-rs](https://github.com/sassman/amoxide-rs) - Manages shell aliases globally, per profile, or per project.
- [atuin](https://github.com/atuinsh/atuin) - A shell history manager with fast search and optional sync.
- [bmm](https://github.com/dhth/bmm) - Bookmark manager for getting to links quickly.
- [dela](https://github.com/aleyan/dela) - Task runner that delegates work to other tools.
- [exabind](https://github.com/junkdog/exabind) - An animated TUI for viewing KDE shortcuts.
- [flyline](https://github.com/HalFrgrd/flyline) - A Bash plugin TUI for an enhanced command line writing experience.
- [fsel](https://github.com/Mjoyufull/fsel) - A TUI app launcher and fuzzy finder for GNU/Linux and BSD.
- [fzf-make](https://github.com/kyu08/fzf-make) - A command line tool that executes make target using fuzzy finder with preview window.
- [graph-tui](https://github.com/mixsoulgithub/graph-tui) - A terminal graph editor with an infinite canvas, orthogonal edge routing and vim-like keys.
- [hwatch](https://github.com/blacknon/hwatch) - Alternative watch command with command history and diffs.
- [kbt](https://github.com/bloznelis/kbt) - Keyboard tester in terminal.
- [latuicon](https://github.com/coko7/latuicon) - Icon picker for emojis, kaomojis, Unicode and Nerd Font glyphs.
- [matchmaker](https://github.com/Squirreljetpack/matchmaker) - A fast, configurable fuzzy searcher for terminal data.
- [material](https://github.com/azorng/material) - A material design color palette for the terminal.
- [nibble](https://github.com/Vaishnav-Sabari-Girish/nibble) - Quick inline TUI components for shell scripts.
- [noble](https://github.com/MertSoylu/noble) - A HUD terminal workspace with tabs and splits, git projects, system sensors and AI coding quota in one screen.
- [omp-manager](https://github.com/psmux/omp-manager) - Browses themes and configures fonts for Oh My Posh.
- [p2pmux](https://github.com/pelazas/p2pmux) - A peer-to-peer terminal multiplexer for sharing sessions across machines.
- [pipr](https://github.com/elkowar/pipr) - Writes shell pipelines interactively.
- [ratspace](https://github.com/orhun/ratspace) - Desktop environment that is entirely a terminal.
- [ratty](https://github.com/orhun/ratty) - GPU-rendered terminal emulator with inline 3D graphics.
- [rmux](https://github.com/Helvesec/rmux) - Terminal multiplexer with a typed SDK for driving CLI and TUI apps.
- [rura](https://github.com/tlipinski/rura) - Builds shell pipelines interactively.
- [sigye](https://github.com/am2rican5/sigye) - A terminal clock with FIGlet fonts, customizable themes, and animated backgrounds.
- [skim](https://github.com/skim-rs/skim) - Fuzzy finder written in Rust.
- [snipt](https://github.com/snipt/snipt) - A text snippet expansion tool with a TUI for managing snippets.
- [splashboard](https://github.com/unhappychoice/splashboard) - A customizable terminal splash rendered on shell startup or directory updates.
- [ssh-portfolio](https://github.com/CompeyDev/ssh-portfolio) - Portfolio served as an app over SSH.
- [suvadu](https://github.com/AppachiTech/suvadu) - Shell history for Zsh and Bash with a searchable TUI, AI coding agent sessions and an MCP server.
- [television](https://github.com/alexpasmantier/television) - A blazingly fast general purpose fuzzy finder for your terminal.
- [ThinkTerm](https://github.com/RoversX/ThinkTerm) - Terminal with a built-in multiplexer that keeps sessions running.
- [tiza](https://github.com/luiscarlosjayk/tiza) - Draws on top of your terminal to explain and teach.
- [trex](https://github.com/blackopsrepl/trex) - A fast tmux session manager with fuzzy finding, per session stats and AI Agent tracking.
- [try-rs](https://github.com/tassiovirginio/try-rs) - Workspace manager for temporary experiments.
- [upmd](https://github.com/rezigned/upmd) - Runs tasks and workflows defined in Markdown.
- [viddy](https://github.com/sachaos/viddy) - Modern watch command with time-machine history and a pager.

### 🌐 Networking and Internet

#### Network Operations and Infrastructure

- [AdGuardian-Term](https://github.com/Lissy93/AdGuardian-Term) - Real-time traffic monitoring and statistics for AdGuard Home.
- [adsb_deku/radar](https://github.com/wcampbell0x2a/adsb_deku#radar-tui) - A terminal radar for displaying aircraft positions from Automatic Dependent Surveillance–Broadcast (ADS-B) data.
- [bandwhich](https://github.com/imsnif/bandwhich) - Displays network utilization by process.
- [blip](https://github.com/picogeeks/blip) - Lightweight internet speed test.
- [clashtui](https://github.com/JohanChane/clashtui) - Client for Mihomo (Clash.Meta) and sing-box.
- [cloudflare-speed-cli](https://github.com/kavehtehrani/cloudflare-speed-cli) - Internet speed test using Cloudflare.
- [discovery-rs](https://github.com/JustPretender/discovery-rs) - A TUI for discovering services on your local network.
- [dnsglobe](https://github.com/514-labs/dnsglobe) - Global DNS propagation checker querying 34 resolvers worldwide, with a world map.
- [dsnitch](https://github.com/infomaniac777/dsnitch) - Real-time network and DNS egress inspector TUI for Docker containers powered by eBPF.
- [FlowLens](https://github.com/power4j/flowlens) - A cross-platform network traffic analyzer with process, IP, and outbound-domain attribution.
- [gping](https://github.com/orf/gping/) - Ping tool with a graph.
- [hostkeep](https://github.com/volodymyr-malishevskyi/hostkeep) - A TUI for editing /etc/hosts: toggle entries, organize them into groups, save with a diff preview and backups.
- [impala](https://github.com/pythops/impala) - TUI for managing wifi on Linux.
- [LazyMQTT](https://github.com/ScottFelder/lazymqtt) - A keyboard-driven terminal client for browsing and publishing messages over the MQTT messaging protocol.
- [mqttui](https://github.com/EdJoPaTo/mqttui) - A terminal client for subscribing to and publishing messages over MQTT.
- [mullvad-tui](https://github.com/d10n/mullvad-tui) - A TUI for Mullvad VPN.
- [netscanner](https://github.com/Chleba/netscanner) - Network scanning tool.
- [netwatch](https://github.com/matthart1983/netwatch) - Network diagnostics for inspecting traffic and connections.
- [nordvpn-tui](https://github.com/Degra02/nordvpn-tui) - A TUI for NordVPN.
- [oryx](https://github.com/pythops/oryx) - A TUI for sniffing network traffic using eBPF.
- [procnetmon](https://github.com/DaCatBeam/procnetmon) - A TUI for monitoring real-time network stats on Linux systems.
- [proxy-scraper-checker](https://github.com/monosans/proxy-scraper-checker) - Scrapes HTTP, SOCKS4 and SOCKS5 proxies from public sources and checks which ones work, with a live TUI of the progress and the fastest proxies.
- [prt](https://github.com/rekurt/prt) - A TUI for monitoring network ports, inspecting owning processes, and managing SSH tunnels.
- [rustnet](https://github.com/domcyrus/rustnet) - A cross-platform network monitoring tool with deep packet inspection.
- [sensor-vision](https://github.com/jcfromsiberia/sensor-vision) - TUI Client for TeamViewer IoT MQTT API for managing IoT Sensors and Metrics.
- [streamtop](https://github.com/Jorji49/streamtop) - A terminal monitor for live video streams with real-time health checks and metrics.
- [trippy](https://github.com/fujiapple852/trippy) - Network diagnostic tool.
- [ttl](https://github.com/lance0/ttl) - Traceroute with live per-hop stats and ASN/geo lookup.
- [unifly](https://github.com/hyperb1iss/unifly) - CLI and TUI for Ubiquiti UniFi networks with live traffic charts, topology, firewall views, an offline demo fleet, and an agent skill.
- [vortix](https://github.com/Harry-kp/vortix) - Terminal UI for WireGuard and OpenVPN with real-time telemetry, leak detection, and kill switch.
- [wireguard-tui](https://github.com/JamilleJung/wireguard-tui) - A Linux TUI for managing WireGuard tunnels with live status, configuration editing, QR import, and backups.
- [wiretui](https://github.com/robin-thoene/wiretui) - A minimal keyboard-driven TUI to manage WireGuard VPN connections.
- [wtfi2](https://github.com/kanywst/wtfi2) - Live network-path diagnostic that pinpoints where your Wi-Fi connection breaks (link, gateway, DNS, WAN) and how to fix it.
- [xfr](https://github.com/lance0/xfr) - An iperf3 alternative with QUIC support.
- [yscan](https://github.com/yetidevworks/yscan) - A TUI-first network scanner with ARP, mDNS, and SSDP discovery.
- [ytunnel](https://github.com/yetidevworks/ytunnel) - A TUI-first CLI for managing Cloudflare Tunnels with custom domains.

#### Remote Access, APIs, and File Transfer

- [Ario](https://github.com/peymanAzad/ario) - A terminal download manager powered by aria2, with scheduled queues, daemon, batch clipboard imports, and BitTorrent support.
- [bunflared](https://github.com/mirkobozzetto/bunflared) - Share localhost on a temporary public HTTPS link through a Cloudflare quick tunnel, with a live traffic dashboard.
- [jdtui](https://github.com/rylos/jdtui) - A TUI for JDownloader 2 over the My.JDownloader API: downloads, link grabber, accounts and settings, from anywhere.
- [JocalSend](https://git.kittencollective.com/nebkor/joecalsend) - Peer to peer local file and data transfer, compatible with [LocalSend](https://github.com/localsend/localsend)
- [lazy-etherscan](https://github.com/woxjro/lazy-etherscan) - A Simple Terminal UI for the Ethereum Blockchain Explorer.
- [nyaa](https://github.com/Beastwick18/nyaa) - A nyaa.si tui tool for browsing and downloading torrents.
- [omnyssh](https://github.com/timhartmann7/omnyssh) - SSH client and server manager with a metrics dashboard, tabbed terminal, and SFTP.
- [pikpaktui](https://github.com/Bengerthelorf/pikpaktui) - TUI and CLI client for PikPak cloud storage with multi-column browsing, image previews, and downloads.
- [purple](https://github.com/erickochen/purple) - TUI SSH config manager & launcher with fuzzy search, tags, cloud provider sync, tunnels and command snippets for server management.
- [ratclone](https://github.com/SyscallBrain/ratclone) - Browse rclone remotes in one or two panes, and copy or move between them with transfers that keep running in the background.
- [rustmission](https://github.com/intuis/rustmission) - TUI for the Transmission daemon.
- [slumber](https://github.com/LucasPickering/slumber) - Terminal-based HTTP/REST client.
- [ssh-list](https://github.com/akinoiro/ssh-list) - SSH connection manager.
- [sshs](https://github.com/quantumsheep/sshs) - Browse and connect to hosts from your ~/.ssh/config.
- [superseedr](https://github.com/Jagalite/superseedr) - BitTorrent client with themes, BitTorrent v2, and VPN-aware Docker setups.
- [terminusdm](https://github.com/sumoduduk/terminusdm) - Cross Platform Terminal Download Manager.
- [TermiRs](https://github.com/caelansar/termirs) - A modern, async SSH terminal client.
- [termscp](https://github.com/veeso/termscp) - A feature rich terminal UI file transfer and explorer with support for SCP/SFTP/FTP/S3/SMB.
- [traxor](https://github.com/kristoferssolo/traxor) - A TUI for managing Transmission torrents.
- [vincenzo](https://github.com/gabrieldemian/vincenzo) - A bittorrent client for the terminal with vim-like keybindings.

#### Communications and Social

- [bitchat-tui](https://github.com/vaibhav-mattoo/bitchat-tui) - Peer-to-peer Bluetooth encrypted chat.
- [Chat-gRPC](https://github.com/Atheer2104/chat-grpc) - A Real-time Chat Microservice built in Rust using gRPC, including a TUI client.
- [concord](https://github.com/chojs23/concord) - A TUI client for Discord.
- [eipi.boo](https://github.com/bytehunt/eipi.boo) - A 2D world of anonymous confession cards served over SSH.
- [Elma](https://github.com/roblillack/elma) - A keyboard-driven email client for Gmail, JMAP, and IMAP with threads, labels, server-side search, and OpenPGP.
- [faro](https://github.com/harababurel/faro) - An unofficial Signal client for the terminal, built for tmux and SSH.
- [Franking](https://github.com/blackopsrepl/Franking) - A TUI email client with an app-owned IMAP/SMTP engine, PGP and S/MIME, and a local maildir backend.
- [heatsync-tui](https://github.com/mellen9999/heatsync-tui) - Twitch, Kick and YouTube live chat in the terminal, with real emotes and vim keys.
- [hnr](https://github.com/prasanthj/hnr) - A terminal UI for Hacker News — browse feeds, read threaded comments, vote, reply, search, and bookmark.
- [hopchat](https://github.com/bahdotsh/hopchat) - Offline, end-to-end encrypted chat for your local network, with no server, internet or accounts.
- [iamb](https://github.com/ulyssa/iamb) - A matrix chat client with vim keybindings.
- [late-sh](https://github.com/mpiorowski/late-sh) - Cozy clubhouse with chat, games, and tech news served over SSH.
- [lobtui](https://github.com/pythops/lobtui) - TUI for lobste.rs website.
- [matrix-rat](https://github.com/tylerstyle/matrix-rat) - A mouse-friendly, end-to-end encrypted Matrix client for the terminal, built with Ratatui. The same UI runs in the browser and on phones.
- [mxr](https://github.com/planetaryescape/mxr) - Local-first email client with Vim-style navigation, multi-account sync, and full-text search.
- [nostui](https://github.com/akiomik/nostui) - A TUI client for Nostr.
- [omaro](https://github.com/Rolv-Apneseth/omaro) - TUI for the lobste.rs website.
- [outlook](https://github.com/BiteFoundry/outlook) - Terminal UI, CLI, local HTTP API, and MCP server for Microsoft Outlook mail, calendar, contacts, and To Do with offline SQLite FTS5 search.
- [perch](https://github.com/ricardodantas/perch) - Social client for Mastodon and Bluesky.
- [Postal](https://github.com/kryptamine/postal) - A keyboard-driven email client for Gmail, Outlook, iCloud, and any IMAP server that shows HTML mail with its layout and keeps everything on your machine.
- [rail](https://github.com/vitosans/rail) - A local-first terminal mail client for Gmail and Microsoft 365.
- [rtg](https://github.com/bercly0b/rtg) - Fast, vim-like Telegram TUI client, built on TDLib.
- [rvIRC](https://github.com/KaraZajac/rvIRC) - A TUI client for IRC.
- [siggy](https://github.com/johnsideserf/siggy) - Signal messenger client with Vim keybindings.
- [social-terminal-clients](https://github.com/nao1215/social-terminal-clients) - Read threads and view photos on Bluesky, Misskey, Mastodon and Nostr without leaving the terminal.
- [tdl-next](https://github.com/beautifulrem/tdl-next) - Resumable Telegram downloader, uploader, and exporter.
- [teams](https://github.com/BiteFoundry/teams) - A terminal UI, CLI, local HTTP API, and MCP server for Microsoft Teams with inline terminal images and SQLite FTS5 search.
- [termtastic](https://github.com/acelot/termtastic) - Meshtastic console client.
- [tgt](https://github.com/FedericoBruzzone/tgt) - A TUI for Telegram written in Rust.
- [tincan](https://github.com/bilalyazicioglu/tincan-cli) - Peer-to-peer voice and text chat with no server.
- [tmail](https://github.com/tuna4ll/tmail) - Email client with a spatial workspace.
- [tmpmail](https://github.com/qorvyx/tmpmail) - Disposable email in the terminal, with live mail and one-key verification codes.
- [tsuchita](https://github.com/kamiyaa/tsuchita) - A client-server notification center for desktop notifications on Linux.
- [tuisky](https://github.com/sugyan/tuisky) - TUI client for Bluesky.
- [twitch-tui](https://github.com/Xithrius/twitch-tui) - Twitch chat in the terminal.
- [wptui](https://github.com/Andiveli/wptui) - Keyboard-driven WhatsApp client.
- [youtube-chat-rs](https://github.com/efekrskl/youtube-chat-rs) - A terminal UI for viewing YouTube live chat.

### 👨‍💻 System Administration

#### Monitoring, Diagnostics, and Logs

- [amdtop](https://github.com/lhl/amdtop) - An nvitop-style monitor for AMD GPUs and NPUs.
- [Aperture](https://github.com/stylebending/Aperture) - Diagnostic TUI for Windows power users.
- [bottom](https://github.com/ClementTsang/bottom) - Cross-platform graphical process/system monitor.
- [bpftop](https://github.com/jfernandez/bpftop) - A real-time monitor for Linux eBPF programs, showing runtime, event rate, and CPU usage.
- [cpustate-tui](https://github.com/mkulke/cpustate-tui) - A bootable TUI for inspecting x86_64 CPU state.
- [crashdump_viewer_cli](https://github.com/WhatsApp/crashdump_viewer_cli) - Viewer for Erlang/OTP crash dumps.
- [dgxtop](https://github.com/DennySORA/dgxtop) - Monitor for NVIDIA GPUs on Linux and DGX Spark.
- [diskwatch](https://github.com/matthart1983/diskwatch) - Single-host, read-only disk diagnostics TUI.
- [eprofiler-tui](https://github.com/rogercoll/eprofiler-tui) - eBPF profiler flamegraph viewer.
- [erldash](https://github.com/sile/erldash) - A simple, terminal-based Erlang dashboard.
- [gentooplz](https://github.com/JustRoccat/gentooplz) - A live terminal dashboard for Gentoo package builds.
- [grafatui](https://github.com/fedexist/grafatui) - Viewer for Prometheus metrics and Grafana dashboards.
- [ibtop](https://github.com/JannikSt/ibtop) - Real-time monitor for InfiniBand networks.
- [jolt](https://github.com/jordond/jolt) - Battery and energy monitor for macOS and Linux.
- [journalview](https://github.com/codervijo/journalview) - A TUI for browsing and filtering systemd journal logs.
- [kernwatch](https://github.com/matthart1983/kernwatch) - Linux kernel diagnostics for scheduling and memory.
- [kmon](https://github.com/orhun/kmon) - Linux Kernel Manager and Activity Monitor.
- [lazytail](https://github.com/raaymax/lazytail) - Log viewer for application development.
- [logss](https://github.com/todoesverso/logss) - A simple cli for logs splitting.
- [metropolis](https://github.com/5c0/metropolis) - Cyberpunk system monitor that renders kernel metrics as a city skyline.
- [mobicat](https://github.com/yamamoto7/mobicat) - View one app's Android and iOS simulator logs with the same keys and filters, with crashes grouped with their stack traces.
- [neboto](https://github.com/neboto/neboto-tui) - A read-only, keyboard-driven browser for AWS resources across services, regions and accounts, with search, jumps between related resources and CloudWatch metrics.
- [orbit-tui](https://github.com/ziuus/orbit-tui) - Keyboard-driven terminal system dashboard (~3MB, 0.5% CPU) with CPU, memory, disk, network, GPU, processes, and audio visualizer.
- [pik](https://github.com/jacek-kurlit/pik) - Interactive process killer.
- [profile-bee](https://github.com/zz85/profile-bee) - eBPF CPU profiler with stack unwinding.
- [pstop](https://github.com/psmux/pstop) - An htop-style monitor for Windows with per-core CPU bars and a tree view.
- [rdmatop](https://github.com/uccl-project/rdmatop) - An htop-like monitor for RDMA networking.
- [rigtop](https://github.com/akivajp/rigtop) - System monitor for workstations, laptops and NAS with storage health, per-process GPU memory and many hosts over SSH.
- [rip](https://github.com/cesarferreira/rip) - Fuzzy finder for finding and killing processes.
- [SEE](https://github.com/NustyFrozen/SEE) - Look up service logs and events.
- [socktop](https://github.com/jasonwitty/socktop) - Remote system monitor.
- [swaptop](https://github.com/luis-ota/swaptop) - Swap usage monitor.
- [syswatch](https://github.com/matthart1983/syswatch) - System diagnostics for investigating resource use over time.
- [toptop](https://github.com/ur-grue/toptop) - System monitor with a local-inference view: live tokens/sec, GPU compute-vs-bandwidth, VRAM-spill verdicts.
- [tuistash](https://github.com/edmocosta/tuistash) - A TUI for monitoring Logstash.
- [vector](https://github.com/vectordotdev/vector) - A high-performance observability data pipeline.
- [vTUI](https://github.com/noclue/vtui) - Explore vSphere in style, with vCenter and ESXi both included.
- [winproc-tui](https://github.com/TX230/winproc-tui) - Process monitoring tool with live metrics, time-series graphs, A/B comparison.
- [wsltop](https://github.com/adachi6k/wsltop) - Unified Windows, WSL, and Docker monitor that shows what is using CPU behind VmmemWSL.
- [zenith](https://github.com/bvaisvil/zenith) - Cross-platform monitoring tool for system stats.

#### Containers and Orchestration

- [b4n](https://github.com/fioletoven/b4n) - A terminal-based tool for browsing Kubernetes resources.
- [ducker](https://github.com/robertpsoane/ducker) - A terminal app for managing Docker containers, inspired by K9s.
- [kdash](https://github.com/kdash-rs/kdash) - A simple and fast dashboard for Kubernetes.
- [kftui](https://github.com/hcavarsan/kftray/blob/main/README.md#kftui) - A TUI to manage multiple kubectl port-forward commands, with support for UDP and Kubernetes proxy.
- [kubectl-watch](https://github.com/imuxin/kubectl-watch) - A kubectl plugin to provide a pretty delta change view of being watched Kubernetes resources.
- [kubetui](https://github.com/sarub0b0/kubetui) - TUI for real-time monitoring of Kubernetes resources.
- [kudu](https://github.com/pythops/kudu) - Create and manage virtual machines on Linux.
- [oxker](https://github.com/mrjackwills/oxker) - Simple TUI to view & control Docker containers.
- [reeve](https://github.com/yetidevworks/reeve) - Manages a local web stack as per-user services: Caddy, Apache or nginx, per-vhost PHP-FPM versions, databases, local SSL, and wildcard DNS.
- [sofka](https://github.com/nklmilojevic/sofka) - Async Kubernetes TUI built on kube-rs.
- [stevedore](https://github.com/takumiymd/stevedore) - A fast, keyboard-driven terminal UI for managing Docker containers and Compose stacks.
- [talos-pilot](https://github.com/Handfish/talos-pilot) - Talos node monitoring, log streaming, and etcd health.
- [virsh-tui](https://github.com/SyscallBrain/virsh-tui) - Manage libvirt virtual machines with Vim keys and live CPU, memory, disk and network graphs, showing the virsh command behind every action.
- [vm-curator](https://github.com/mroboff/vm-curator) - Build and manage QEMU/KVM virtual machines.

#### OS, Storage, and Package Management

- [brew-explorer](https://github.com/cosmincatalin/brew-explorer) - A TUI for exploring and managing your Homebrew packages with ease.
- [caligula](https://github.com/ifd3f/caligula) - A user-friendly, lightweight TUI for disk imaging.
- [dfdisk](https://github.com/tylerstyle/dfdisk) - Modern forensic disk imaging, damaged media rescue and evidence management.
- [dfdu](https://github.com/jordond/dfdu) - Disk usage browser with treemap and cleanup.
- [dotstate](https://github.com/serkanyersen/dotstate) - Secure dotfile manager.
- [dua-cli](https://github.com/Byron/dua-cli) - View disk space usage and delete unwanted data, fast.
- [lazyrsync](https://github.com/westpoint-io/lazyrsync) - A TUI for rsync: reusable profiles, a dry-run diff preview, and live run progress.
- [lemurs](https://github.com/coastalwhite/lemurs) - A customizable TUI login manager for Linux and BSD.
- [linutil](https://github.com/ChrisTitusTech/linutil) - A distro-agnostic toolbox designed to simplify everyday Linux tasks.
- [linux-boot-analyzer](https://github.com/06ergin06/linux_boot_analyzer_tui) - A TUI that analyses Linux boot time and manages systemd services, autostart entries, profiles and restore points.
- [mirro-rs](https://github.com/rtkay123/mirro-rs) - An Arch Linux mirrorlist manager with a TUI.
- [pacman-utils](https://github.com/ankur3-101106/pacman-utils) - A keyboard-driven Arch Linux system manager with pacman, AUR, and reflector tools.
- [Pacsea](https://github.com/Firstp1ck/Pacsea) - Search and install pacman and AUR packages.
- [parui](https://github.com/Vonr/parui) - A TUI frontend for Arch User Repository helpers such as paru and yay.
- [rwx](https://github.com/vncsmnl/rwx) - Interactive Unix file permissions and ownership manager.
- [settings-tui](https://github.com/ziuus/settings-tui) - Universal Linux Settings Center for your terminal (D-Bus, PipeWire, BlueZ, Hyprland, systemd).
- [systemctl-tui](https://github.com/rgwood/systemctl-tui) - A fast, simple TUI for interacting with systemd services and their logs.
- [systemd-manager-tui](https://github.com/matheus-git/systemd-manager-tui) - A program for managing systemd services through a TUI.
- [systeroid](https://github.com/orhun/systeroid) - A terminal UI for reading and changing Linux kernel parameters.
- [tray-tui](https://github.com/Levizor/tray-tui) - System tray for the terminal.
- [tuigreet](https://github.com/tuigreet/tuigreet) - Graphical console greeter for greetd.

#### Batch, Database, and Cluster Operations

- [flowrs](https://github.com/jvanbuel/flowrs) - A k9s-style TUI for monitoring and managing Apache Airflow DAGs, runs, tasks and logs.
- [lazyslurm](https://github.com/hill/lazyslurm) - A lazygit-style terminal UI for Slurm. Monitor jobs, tail logs, and inspect nodes and partitions.
- [pgmon](https://github.com/nbari/pgmon) - A TUI for monitoring PostgreSQL databases.
- [pgtui](https://codeberg.org/kdwarn/pgtui) - A PostgreSQL TUI client that uses your terminal editor for inserts and updates.
- [redis-rover](https://github.com/danik-tro/redis-rover) - A keyboard-driven Redis TUI for browsing keys, editing values, and monitoring live server metrics with safety.
- [slurmer](https://github.com/wjwei-handsome/Slurmer) - A TUI for monitoring and managing SLURM jobs.
- [sqwatch](https://github.com/fedonman/sqwatch) - A live SLURM queue dashboard.
- [turm](https://github.com/karimknaebel/turm) - A TUI for the Slurm Workload Manager to view, tail logs, and cancel jobs.
- [Yozefu](https://github.com/MAIF/yozefu/) - A TUI for exploring data of a Kafka cluster.

### 🔌 Hardware and Embedded

- [adsb_deku](https://github.com/rsadsb/adsb_deku) - ADS-B decoder with a radar display.
- [blendr](https://github.com/dmtrKovalenko/blendr) - A terminal UI for browsing, connecting to, and inspecting Bluetooth Low Energy devices.
- [bluetui](https://github.com/pythops/bluetui) - A TUI for managing Bluetooth devices.
- [btlescan](https://github.com/ztroop/btlescan) - A terminal UI for scanning Bluetooth Low Energy devices and inspecting their services and characteristics.
- [ComChan](https://github.com/Vaishnav-Sabari-Girish/ComChan) - A minimal serial monitor with plotter TUI.
- [framework-tool-tui](https://github.com/grouzen/framework-tool-tui) - A TUI for controlling and monitoring Framework Computers hardware.
- [maccel](https://github.com/Gnarus-G/maccel) - A mouse acceleration driver for Linux, and a TUI to control some parameters.
- [macmon](https://github.com/vladkens/macmon) - Sudoless performance monitoring for Apple Silicon processors.
- [Mnyaoo32](https://github.com/intuis/mnyaoo32) - An IRC client for ESP32 devices with a Ratatui-based interface.
- [MTUI](https://github.com/inowattio/mtui) - A terminal client for Modbus industrial devices.
- [mxmon](https://github.com/yusufmo1/mxmon) - Sudoless Apple Silicon monitor with per-process watts, a live chassis heat map, and a JSON contract for scripts and agents.
- [napwatch](https://github.com/Tuguberk/napwatch) - Diagnoses and controls macOS power/battery behavior: dark wakes, Power Nap, live drain rate, and per-process power draw.
- [nightlight-tui](https://github.com/umutdinceryananer/nightlightd) - Dashboard for the nightlightd screen colour temperature daemon.
- [nviwatch](https://github.com/msminhas93/nviwatch) - Interactive TUI for monitoring NVIDIA GPU metrics, processes, and power, with bar and tabbed graph views.
- [Phone-OS](https://github.com/Julien-cpsn/Phone-OS) - A modern Phone OS for ESP32 CYD (Cheap Yellow Display).
- [qmassa!](https://github.com/ulissesf/qmassa) - Displays GPU devices usage stats on Linux.
- [quokka](https://github.com/dutradotdev/quokka) - A TUI to inspect and tidy a USB-connected iPhone from macOS: storage, apps, media, syslog viewer.
- [sdrtop](https://github.com/musithang/sdrtop) - Monitor for SDR hardware.
- [suzui-rs](https://github.com/thatdevsherry/suzui-rs) - A terminal viewer for Suzuki engine data over the Suzuki Serial Data Line.
- [tegratop](https://github.com/pythops/tegratop) - TUI monitoring tool (top like) for Nvidia jetson boards.
- [thinkfan-tui](https://github.com/karjonas/thinkfan-tui) - A terminal-based Linux application for fan control and temperature monitoring on ThinkPad laptops.
- [usbtree](https://github.com/gnomeria/usbtree) - Live USB device tree that needs no root or libusb.
- [v4l-tui](https://github.com/sermuns/v4l-tui) - Configure webcams on Linux via Video4Linux. TUI alternative to `v4l2-ctl`.
- [workspace-climate-control](https://github.com/dmtrKovalenko/workspace-climate-control) - CO2 sensor dashboard for an open-source sensor.
- [yap](https://github.com/nullstalgia/yap) - Friendly serial terminal.

### 🔐 Security and Identity

- [chamber](https://github.com/mikeleppane/chamber) - A TUI for managing secrets.
- [cotp](https://github.com/replydev/cotp) - An encrypted command-line authenticator for time- and counter-based one-time passwords.
- [cretopass](https://github.com/Dmitrytuk/cretopass) - An offline password manager that stores a tree of secrets with custom fields in a single age-encrypted file.
- [crossfyre-toolchain](https://github.com/clickswave/crossfyre-toolchain) - Recon and vulnerability scanning engines with live dashboards for finding subdomains, open ports and hidden web content.
- [flawz](https://github.com/orhun/flawz) - A TUI for browsing software vulnerabilities from the Common Vulnerabilities and Exposures (CVE) database.
- [gpg-tui](https://github.com/orhun/gpg-tui) - A TUI for managing GnuPG encryption keys.
- [hacksguard](https://github.com/Rhacknarok/hacksguard) - Static malware analysis with PE, ELF and Mach-O parsing and YARA scanning.
- [jwt-ui](https://github.com/jwt-rs/jwt-ui) - A command line UI for decoding/encoding JSON Web Tokens.
- [lazybw](https://github.com/SyscallBrain/lazybw) - A keyboard-first TUI for the Bitwarden vault, built on the official Bitwarden CLI.
- [oak-keyring](https://github.com/OpenKeyring/oak-keyring) - A local-first password manager that keeps vault management interactive, keyboard-driven, and in the terminal.
- [passepartui](https://github.com/kardwen/passepartui) - A TUI for managing the pass password store.
- [sbom-tools](https://github.com/sbom-tool/sbom-tools) - Diff and score SBOMs with an interactive viewer.
- [ThreatDeck](https://github.com/gripebomb/ThreatDeck) - Threat intelligence monitoring and alerting.
- [YADB](https://github.com/izya4ka/yadb) - A TUI for discovering hidden directories and files on web servers.

### 📝 Productivity and Planning

#### Tasks, Projects, and Calendars

- [atlassian](https://github.com/BiteFoundry/atlassian) - Unified Jira and Confluence TUI, CLI, HTTP API, and MCP server with local SQLite FTS5 search and inline image previews.
- [aven](https://github.com/raine/aven) - A local-first task manager for power users and agents, with a keyboard-driven TUI and agent-first CLI.
- [basilk](https://github.com/GabAlpha/basilk) - A TUI to manage your tasks with minimal kanban logic.
- [fast-folder](https://github.com/cristocola/fast-folder) - A terminal tool that creates project folders from templates and finds them again by ID, name or tag.
- [flow](https://github.com/jsubroto/flow) - Keyboard-first Kanban board with local and Jira-backed boards.
- [Jirust](https://github.com/Code-Militia/jirust) - A Jira TUI.
- [judo](https://github.com/giacomopiccinini/judo) - A multi-database TUI for ToDo lists.
- [kanban](https://github.com/kanban-rs/kanban) - TUI kanban board for projects management with sprint tracking and task prioritization.
- [linear-tui](https://github.com/solcreek/linear-tui) - A Linear client that gets all its data from linearctl's JSON interface.
- [lt](https://github.com/markmarkoh/lt) - An unofficial TUI client for Linear.app.
- [mirador](https://github.com/jchultarsky/mirador) - A personal dashboard with world clocks, calendar, weather, tasks, notes, a market watchlist and live CPU and network graphs.
- [Planner123](https://github.com/blackopsrepl/Planner123) - A local-first TUI calendar with an AI planning inbox that schedules your to-dos into reviewable proposals, plus Google Calendar sync and .ics import.
- [Rust-Kanban](https://github.com/yashs662/rust_kanban) - A kanban board for the terminal.
- [sc-cli](https://github.com/lnds/sc-cli) - A TUI for Shortcut (formerly know as Clubhouse) a project management tool for teams.
- [taskfinder](https://crates.io/crates/taskfinder) - Extract and display tasks from plain text files, hooking into your default terminal-based editor for editing.
- [taskim](https://github.com/RohanAdwankar/taskim) - Task manager with a monthly calendar view and Vim-style motions.
- [taskwarrior-tui](https://github.com/kdheepak/taskwarrior-tui) - TUI for the Taskwarrior command-line task manager.
- [tatuin](https://github.com/panter-dsd/tatuin) - A terminal task manager that aggregates tasks from multiple providers.
- [td](https://github.com/holly-hacker/td) - A graph-based TUI to-do app.
- [tsk](https://github.com/smarzban/tsk) - Shared task board for you and your agents, with a TUI for you and a CLI for them.
- [tuxedo](https://github.com/webstonehq/tuxedo) - A fast, keyboard-driven terminal UI for todo.txt.
- [vault-tasks](https://github.com/louis-thevenet/vault-tasks) - TUI Markdown Task Manager.

#### Notes and Journaling

- [basalt](https://github.com/erikjuhani/basalt) - Obsidian note manager.
- [bitefoundry-obsidian](https://github.com/BiteFoundry/obsidian) - Local-first Obsidian vault TUI, CLI, HTTP API, and MCP server with an interactive Braille knowledge graph and SQLite FTS5 search.
- [clin-rs](https://github.com/reekta92/clin-rs) - Feature-packed note manager inspired by Obsidian.
- [ekphos](https://github.com/nostacks/ekphos) - Lightweight Markdown research tool inspired by Obsidian.
- [emeraldian](https://github.com/iamrohithrnair/emeraldian) - Obsidian vault client with live-preview notes and backlinks.
- [glues](https://github.com/gluesql/glues) - A sync-enabled TUI note-taking app with Git, CSV, and JSON support.
- [kimün](https://github.com/nico2sh/kimun) - A terminal-based Markdown note taking app that combines an interactive TUI with a scriptable CLI for automation.
- [MDDock](https://mddock.com) - Local-first Markdown notes app with a full ratatui TUI (live rendering, mermaid, grep) and an MCP server so AI agents read the same notes.
- [notion](https://github.com/BiteFoundry/notion) - Terminal UI, CLI, local HTTP API, and MCP server for Notion workspaces with block editing, database queries, inline images, and local SQLite FTS5 search.
- [quick-note](https://github.com/daniel-valencia-ts/quick-note) - A simple note-taking tool.
- [revw](https://github.com/rlelf/revw) - A vim-like TUI for managing notes and resources.
- [rucola](https://github.com/Linus-Mussmaecher/rucola) - Terminal-based markdown note manager.
- [shiki](https://github.com/sazardev/shiki) - Yazi-style note-taking app with git-backed notebooks.
- [Shoin](https://github.com/nol00p/Shoin) - A distraction-free Markdown editor with Vim keys, live preview, math and Mermaid diagrams.
- [tmmpr](https://github.com/tanciaku/tmmpr) - (Archived) Terminal mind mapper.
- [tui-journal](https://github.com/AmmarAbouZor/tui-journal) - Journaling/Notes-taking terminal-based app.
- [writui](https://github.com/aakashns/writui) - A Markdown writing app with an encrypted local vault, named versions, and mouse and keyboard controls.

#### Finance and Markets

- [alphai-tui](https://github.com/makeev/alphai-tui) - A stock dashboard with quotes, candlestick charts, AI-scored news and SEC Form 4 insider activity.
- [budget-tracker-tui](https://github.com/Feromond/budget-tracker-tui) - A fast, keyboard-driven TUI for tracking expenses, tracking investments, and analyzing your budget with ease.
- [etop](https://github.com/paradigmxyz/etop) - An htop-like monitor for Ethereum and other EVM chains.
- [fitui](https://github.com/ayanchavand/fitui) - A terminal-based personal finance tracker and budgeting with TUI.
- [helius-finance-tracker](https://github.com/Helius-Finance/helius-finance-tracker) - Local-first finance tracker with budgets and recurring items.
- [invoicepilot](https://github.com/adolfousier/invoicepilot) - A TUI for automating invoice and bank statement fetching from Gmail to Google Drive.
- [longbridge-terminal](https://github.com/longbridge/longbridge-terminal) - Client for the Longbridge trading platform with real-time market data.
- [portfolio_rs](https://github.com/MarkusZoppelt/portfolio_rs) - Financial investment portfolio manager.
- [Rex](https://github.com/TheRustyPickle/Rex) - A TUI for managing Incomes and Expenses.
- [tickrs](https://github.com/tarkah/tickrs) - Stock market ticker in the terminal.
- [vaultbook-lite](https://github.com/franvault/vaultbook-lite) - Pure-Rust, read-only Polymarket CLOB V2 L2 orderbook TUI, latency/gap monitor, deterministic shadow simulator, and local SQLite audit logger with compile-time egress host allowlisting.

#### Focus, Habits, and Time

- [clock-tui](https://github.com/race604/clock-tui) - Clock with a timer and stopwatch.
- [focusd](https://github.com/bibekbhusal0/focusd) - A terminal pomodoro timer with daemon, stats, history, streak, and nice interface.
- [hustle-tracker](https://github.com/adolfousier/hustle-tracker) - A privacy-first TUI to track what apps you use and how long you spend on them.
- [isw](https://gitlab.com/thom-cameron/isw) - A simple terminal stopwatch application for pomodoro etc.
- [pomodoro-time-chamber](https://github.com/andersondanilo/pomodoro-time-chamber) - Pomodoro timer that helps you estimate better, with Lua plugins.
- [Respire](https://github.com/ElevenJune/respire) - A breathing app to take a break directly from your terminal.
- [rusty-krab-manager](https://github.com/aryakaul/rusty-krab-manager) - A terminal time-management TUI inspired by the Pomodoro technique.
- [sprout](https://github.com/kb019/sprout) - A terminal habit tracker with GitHub-style activity heatmap, streak tracking and goal management.
- [timr-tui](https://github.com/sectore/timr-tui) - TUI to organize your time: Pomodoro, Countdown, Timer, Event.
- [Tomatui](https://github.com/Hiro-Chiba/tomatui) - A terminal Pomodoro timer with a one-line mode, a full-screen display, and local focus statistics.
- [void](https://github.com/p6laris/Void) - A focus app with built-in task management, streak tracking, and customizable break schedules.
- [work-tuimer](https://github.com/Kamyil/work-tuimer) - A TUI for easier time tracking each day, task-per-task with summaries.
- [zonetimeline-tui](https://github.com/findyourexit/zonetimeline-tui) - Visual time zone comparison with live timeline ribbons, working-hours overlap, and a world map view.

### 📚 Reading and Learning

- [bbcli](https://github.com/hako/bbcli) - A terminal-based BBC News reader featuring a compact, numbered list interface with vim-like navigation.
- [bulletty](https://github.com/crocidb/bulletty) - Feed reader that stores articles as Markdown.
- [cargo-thesaurust](https://github.com/quietpigeon/cargo-thesaurust) - A terminal-based dictionary app.
- [christ-cli](https://github.com/whoisyurii/christ-cli) - Bible reader.
- [clavirio](https://github.com/alexylon/clavirio) - A touch-typing tutor with lessons for QWERTY, Dvorak and Colemak, an on-screen keyboard with finger hints, and drills of your weakest keys.
- [Didakt](https://github.com/hexaquarks/didakt) - Search millions of research papers, read and annotate PDFs, and take Markdown notes without leaving your terminal.
- [eilmeldung](https://github.com/christo-auer/eilmeldung) - A TUI RSS reader based on the news_flash library inspired by Neovim and co.
- [fastcards](https://github.com/indium114/fastcards) - A CLI spaced-repetition flashcard study tool.
- [feedr](https://github.com/bahdotsh/feedr) - A terminal-based RSS/Atom feed reader with a TUI.
- [herdfold](https://github.com/azihsoyn/herdfold) - A book reader that lays long text out as facing pages, with notes, vertical Japanese, and an AI agent to ask.
- [hncli](https://github.com/pierreyoda/hncli) - Hacker News read-only TUI.
- [kanash](https://github.com/benoitlx/kanash) - Learn Kana in your terminal.
- [keybr-tui](https://github.com/y0sif/keybr-tui) - Adaptive touch-typing practice that finds the keys slowing you down and drills them, a port of the keybr.com algorithm.
- [kktypr](https://github.com/kk376/kktypr) - Terminal touch typing academy and developer code syntax trainer in pure Rust.
- [leetcode-tui](https://github.com/akarsh1995/leetcode-tui) - Browse and solve LeetCode questions.
- [ostt](https://github.com/kristoferlund/ostt) - Open Speech-to-Text recording tool with real-time volume metering and transcription.
- [Papr](https://github.com/AfrozSaqlain/Papr) - Find, download, and organize arXiv papers.
- [repeater](https://github.com/shaankhosla/repeater) - Spaced-repetition flashcards.
- [rsstig](https://github.com/indium114/rsstig) - An unconventional terminal RSS/Atom reader.
- [russ](https://github.com/ckampfe/russ) - RSS reader with vim-like controls.
- [scribe](https://github.com/programmersd21/scribe) - Offline, CPU-only speech-to-text in the terminal. Transcribe local audio files or URLs, stream transcripts, and export results.
- [scriptor](https://github.com/giacomopiccinini/scriptor) - A (medieval) local speech-to-text TUI & CLI.
- [synd](https://github.com/ymgyt/syndicationd) - A TUI feed viewer.
- [thokr](https://github.com/jrnxf/thokr) - Typing test with visualized results and history.
- [tts-tui](https://github.com/lesleyrs/tts-tui) - Text to speech app that reads from clipboard.
- [ttyper](https://github.com/max-niederman/ttyper) - Terminal-based typing test.
- [ttypr](https://github.com/tanciaku/ttypr) - (Archived) Terminal typing practice.

### 🎵 Music and Media

#### Players and Streaming Clients

- [almavorn](https://github.com/Molten-Zharr/Almavorn) - A customizable music player for both desktop and terminal - choose GUI or TUI version. Streaming services, local files, statistics, lyrics and more.
- [angry-duiker](https://gitlab.com/fizzizist/angry-duiker-2) - A TUI for streaming music from network media servers using DLNA.
- [audium](https://github.com/takashialpha/audium) - A keyboard-driven music app for people who live in the terminal.
- [classfi](https://github.com/carmiac/classfi) - A focused streaming music player for classical music.
- [cloofy](https://github.com/parda21/cloofy) - Spotify and YouTube Music client that plays on its own, with Home, Spotify's DJ, synced lyrics and real cover art.
- [CNMPlayer](https://github.com/professor-lee/CNMPlayer) - A cross-platform Netease Cloud Music player with audio visualization.
- [deezer-tui](https://github.com/Tatayoyoh/deezer-tui) - Deezer music TUI with included background player.
- [Feather](https://github.com/13unk0wn/Feather) - A lightweight YouTube Music client.
- [fum](https://github.com/qxb3/fum) - A fully ricable tui-based music client.
- [gtm](https://github.com/craftty-org/gtm) - Feature rich audio player built for terminal enthusiasts.
- [hark](https://github.com/junaydirfan/hark) - A light terminal podcast player for any public RSS feed, with its own audio engine, chapters and OPML import.
- [jellyfin-tui](https://github.com/dhonus/jellyfin-tui) - A music streaming client for Jellyfin.
- [miniam](https://github.com/Wian1977/miniam) - Apple Music in the terminal with true-color album art and a live spectrum that follows each frequency band.
- [music-tui](https://github.com/WindustH/music-tui) - An MPD-backed music player with covers, synced lyrics, and a visualizer.
- [myx](https://github.com/HaseebKhalid1507/Myx) - Modern Spotify player for the terminal. With reactive themes.
- [NoctaVox](https://github.com/Jaxx497/noctavox) - A lightweight, customizable TUI music player for local files.
- [nori](https://github.com/norifm/nori) - A Navidrome, YouTube Music, and SoundCloud player.
- [Oscilla](https://github.com/Noven-Signal/Oscilla) - A lightweight TUI music player for local audio playback, featuring smooth 60 FPS visualizations.
- [pova](https://github.com/P0r0ro/pova) - YouTube Music in the terminal with a btop-style layout, a cava-based visualizer, synced lyrics and album art.
- [qobine](https://github.com/SofusA/qobine) - A Qobuz player with TUI, web, and RFID interfaces.
- [ratune](https://github.com/acmagn/ratune) - A customizable Subsonic music client.
- [rmpc](https://github.com/mierak/rmpc) - A configurable MPD client with album art via terminal image protocols.
- [roon-tui](https://github.com/TheAppgineer/roon-tui) - Roon Remote for the terminal.
- [rs-pug](https://github.com/JustRoccat/rs-pug) - A Neovim-inspired asynchronous music player with a reactive audio visualizer.
- [rustune](https://github.com/dzulfikar08/rustune) - A terminal music player with YouTube search, synced lyrics, Internet radio and Winamp skins.
- [serenIT](https://github.com/ElevenJune/serenIT) - An ambient sound player directly from your terminal.
- [smyx](https://github.com/ayanchavand/Smyx) - A sleek, beautiful music player for Navidrome / OpenSubsonic with dynamic themes.
- [sonora-tui](https://github.com/ColinTenaguillo/sonora-tui) - A terminal music player for TIDAL, Spotify, Apple Music, Deezer, YouTube Music, Subsonic and local files, with hi-res playback, synced lyrics and scrobbling.
- [sparkplayer](https://github.com/dividebysandwich/sparkplayer/tree/main) - A fun terminal based media player with album art and video support.
- [spotatui](https://github.com/LargeModGames/spotatui) - Spotify client with native streaming, synced lyrics, and audio visualization. A direct fork of spotify-tui with continued development and new features.
- [spotify-player](https://github.com/aome510/spotify-player) - An independently developed Spotify player with full feature parity.
- [tonus](https://github.com/lekspa/tonus) - Minimal terminal music player for offline playback.
- [trill](https://github.com/junaydirfan/trill) - A lean Spotify client that plays through Spotify's own player, with synced lyrics, an EQ and local suggestions.
- [trollstov](https://github.com/hikikones/troll) - A music player for the terminal where your files and their metadata are all you need.
- [tusic](https://github.com/eminfedar/tusic) - Lightweight TUI Music Player. Play from YouTube or ~/Music folder easily.
- [yatui](https://github.com/yamusic/yamusic) - A Yandex Music client.
- [Youta](https://github.com/vitaly-zdanevich/youta) - An audio player for YouTube, Yandex Music, podcasts, audiobooks, radio, and local files.
- [ytermusic](https://github.com/ccgauche/ytermusic) - A YouTube Music client.
- [ytkew](https://github.com/dtDhruv/ytkew) - A YouTube Music player inspired by kew.
- [ytmusic-tui](https://github.com/WakaTaira/ytmusic-tui) - A TUI client for YouTube Music with Vim-style navigation and desktop media-control integration.
- [ytui-music](https://github.com/sudipghimire533/ytui-music) - Listen to music from YouTube in the terminal.

#### Audio Tools and Production

- [asak](https://github.com/chaosprint/asak) - A cross-platform audio recording/playback CLI tool.
- [bytebeat-rs](https://github.com/chaosprint/bytebeat-rs) - A terminal tool for generating music from bytebeat expressions.
- [glicol-cli](https://github.com/glicol/glicol-cli) - Cross-platform music live coding in terminal.
- [lrxed](https://github.com/LunaPresent/lrxed) - A TUI application for synchronizing lyrics.
- [miditui](https://github.com/pinkpixel-dev/miditui) - A terminal MIDI player and multi-track piano roll visualizer with SoundFont synthesis.
- [oosc-rs](https://github.com/karasikq/oosc-rs) - A terminal synthesizer that builds sounds from layered waveforms.
- [O₂](https://github.com/coignard/o2) - Rust port of the ORCΛ esoteric programming language and terminal livecoding environment.
- [rusty-pipes](https://github.com/dividebysandwich/rusty-pipes) - Sample-based, MIDI-controlled virtual pipe organ instrument.
- [scope-tui](https://github.com/alemidev/scope-tui) - A terminal audio scope with waveform, vector, and frequency views.
- [sgram-tui](https://github.com/arian-shamaei/sgram-tui) - A calibrated spectrogram analyzer for live mic or audio files, with labeled PNG figure export and a headless render mode.
- [sotf](https://github.com/pierreaubert/sotf) - An audio toolkit that optimizes the sound of headphones and speakers.
- [soundscope](https://github.com/bananaofhappiness/soundscope) - Real-time analysis of audio files, system audio, and microphone input.
- [termixer](https://github.com/l00sed/termixer) - A two-deck mixer with sample pads and a sequencer.
- [tui-wave](https://github.com/biomassa/tui-wave) - An audio file editor.
- [Tuitar](https://github.com/orhun/tuitar) - A portable guitar training tool.
- [wiremix](https://github.com/tsowell/wiremix) - A simple audio mixer for PipeWire.

#### Books, Video, and Creative Media

- [Absotui](https://github.com/pdwaldrop/absotui) - A fast, keyboard-driven TUI client for Audiobookshelf (self-hosted audiobook/podcast server).
- [bookokrat](https://github.com/bugzmanov/bookokrat) - A full-featured EPUB / PDF e-book reader with Vim keybindings.
- [ffdash](https://github.com/bcherb2/ffdash) - A batch AV1 and VP9 video encoding dashboard.
- [Grimoire](https://github.com/kelsierbot/GrimoireTUI) - A cozy writing desk for novels.
- [live-ascii](https://github.com/Arcelyth/live-ascii) - Renders Live2D Cubism models with face tracking.
- [mal-cli](https://github.com/L4z3x/mal-cli) - A terminal client for MyAnimeList.
- [managarr](https://github.com/Dark-Alex-17/managarr) - A TUI and CLI for managing Sonarr, Radarr, and other Servarr applications.
- [manga-tui](https://github.com/josueBarretogit/manga-tui) - Terminal-based manga reader and downloader with image support.
- [MovieBox-TUI](https://github.com/mesamirh/MovieBox-Tui) - Terminal client for discovering and downloading movies and series, with playback in mpv, VLC, or IINA.
- [petiglyph](https://github.com/petipoua/petiglyph) - Turns images and videos into custom font glyphs.
- [ratslate](https://github.com/azihsoyn/ratslate) - An infinite-canvas whiteboard driven by the mouse.
- [readio](https://github.com/hrhrng/readio) - A terminal ebook reader for EPUB, PDF, Markdown, and plain text with optional local text-to-speech.
- [red-table](https://github.com/volker-schukai/red-table) - A keyboard-driven terminal image browser for inspecting, comparing, and selecting photos.
- [TomeShelf](https://github.com/Tuareg0xFFFF/TomeShelf-PUB-) - A client for Audiobookshelf audiobooks and podcasts, with cover images, offline downloads, and media keys.
- [TRNovel](https://github.com/yexiyue/TRNovel) - A terminal novel reader for local and network novels, with AI-assisted book-source generation and TTS playback.
- [tubetui](https://github.com/polblancoo/tubetui) - A YouTube client with tabs, subscriptions, and video embedded in kitty via mpv.
- [tui-slides](https://github.com/Chleba/tui-slides) - Terminal presentation program with modern TUI.
- [visualvault](https://github.com/mikeleppane/visualvault) - A TUI for organizing media files.
- [yams-probe](https://github.com/Leonezz/media-server#yams-probe) - Inspect video frames, audio waveforms and the bits behind codec fields in media files and live streams.
- [youtube-tui](https://github.com/Siriusmart/youtube-tui) - An aesthetically pleasing YouTube client.
- [ytsub](https://github.com/sarowish/ytsub) - A subscriptions only TUI YouTube client.

### 🎮 Games and Entertainment

- [a-puzzle-a-day](https://github.com/mrbjarksen/a-puzzle-a-day) - Generate and browse all solutions to A-Puzzle-A-Day.
- [astray](https://github.com/ekosachev/astray) - TUI-based space strategy game.
- [BalatroTUI](https://github.com/Passeriform/BalatroTUI) - Clone of the card game Balatro.
- [Battleship.rs](https://github.com/deepu105/battleship-rs) - Terminal-based Battleship game.
- [bigbrainwordle](https://github.com/kloki/bigbrainwordle) - A tool to help you cheat with the daily wordle.
- [binbreak](https://github.com/epic-64/binbreak) - Binary number guessing game.
- [Blackjack](https://github.com/skharchikov/blackjack) - Multiplayer Blackjack with a WebSocket server and a terminal client.
- [cgol-tui](https://github.com/jarjk/cgol-tui-rs) - Conway's Game of Life viewer with a TUI in Rust.
- [Chess-tui](https://github.com/thomas-mauran/chess-tui) - Terminal-based Chess game.
- [chessterm](https://github.com/ronaldsuwandi/chessterm) - A Rust-powered chess engine in a terminal.
- [Code2Quest](https://github.com/lucky-straight/code2quest) - A turn-based fantasy RPG with pixel art, drawn in the browser with panels and text laid out by Ratatui.
- [confetty_rs](https://github.com/Handfish/confetty_rs) - Particle system (fireworks, stars) rendered in the terminal.
- [Connect-four](https://github.com/jesper-olsen/connect-four) - Connect-four; interactive game + perfect solver.
- [crosstui](https://github.com/matrixfrog/crossword) - Terminal-based crossword puzzle player.
- [DEADLINE](https://github.com/pinkpixel-dev/deadline) - A haunted late-90s BBS text adventure for your terminal.
- [Dealve](https://github.com/kurama/dealve-tui) - Browse game deals across Steam, GOG, Humble Bundle, Epic Games, and more from your terminal.
- [emux](https://github.com/cris-01000011/emux) - Emulator frontend.
- [enimtui](https://codeberg.org/tranzystorekk/enimtui) - Terminal-based minesweeper knockoff.
- [fishtanks](https://github.com/daniel-retamal/fishtanks) - An ASCII aquarium for the terminal. Go fishing, dungeon crawling, or gamble away.
- [flip7](https://github.com/ilyichv/flip7) - Terminal-based Flip7 game.
- [gameboy](https://github.com/raphamorim/gameboy) - Game Boy emulator that runs in the terminal, web, and desktop.
- [gitlogue](https://github.com/unhappychoice/gitlogue) - A TUI screensaver that visualizes Git commit history in your terminal.
- [GitType](https://github.com/unhappychoice/gittype) - A CLI code-typing game that turns your source code into typing challenges.
- [Inertia](https://github.com/aclfe/inertia) - A 3D physics simulator in your terminal.
- [lifecycler](https://github.com/cxreiff/lifecycler) - Terminal aquarium built for Bevy Game Jam.
- [Maze TUI](https://github.com/agl-alexglopez/maze-tui) - Beautiful visualizations of common maze building and graph searching algorithms.
- [metrocity](https://github.com/Itz-Agasta/metrocity) - Animated pixel-art idle scenes that take over your shell until a keypress.
- [mlbt](https://github.com/mlb-rs/mlbt) - A tui for the MLB Statcast API. Watch a live game using Gameday, or check scores, standings, and stats.
- [modder-rs](https://github.com/JayanAXHF/modder-rs) - A practical TUI to manage and install mods for Minecraft.
- [oXySol](https://github.com/beoArcha/oXyFlow.Solitaire) - A solitaire collection with Klondike, Spider, FreeCell, Pyramid and more, playable by keyboard or mouse.
- [plastic](https://github.com/Amjad50/plastic) - NES emulator with extra ui implemented in ratatui.
- [pokeductor](https://github.com/Huseynteymurzade28/pokeductor) - A terminal Pokédex and evolution analyzer with sprite cards.
- [poketex](https://github.com/ckaznable/poketex) - Simple Pokedex based on TUI.
- [private_poker](https://github.com/theOGognf/private_poker) - A poker library, server, client, and TUI.
- [Rebels in the sky](https://github.com/ricott1/rebels-in-the-sky) - P2P terminal game about spacepirates playing basketball across the galaxy.
- [rotomdex](https://github.com/zdragg/rotomdex) - Pokédex with sprites.
- [Setrixtui](https://github.com/Mjoyufull/Setrixtui) - Tetris-style falling sand game.
- [sharad-ratatui](https://github.com/ProHaller/sharad_ratatui) - A text-based Shadowrun role-playing game.
- [Snake](https://github.com/kriskw1999/ratatui-snake) - Simple terminal based snake game.
- [ssHattrick](https://github.com/ricott1/sshattrick) - A multiplayer terminal version of the Hattrick football-management game, playable over SSH.
- [sued-rs](https://github.com/Danilo-Guedes/sued-rs) - A horror-themed recreation of SueD, the 2000s Brazilian prank oracle.
- [sxtetris](https://github.com/shixinhuang99/sxtetris) - A terminal Tetris game.
- [tage](https://github.com/jacopograndi/tage) - Turn based strategy game with multiplayer, empires and warfare.
- [termfarm](https://github.com/indium114/termfarm) - A simple idle farming game.
- [terminal.pong](https://github.com/IshmamR/terminal.pong) - Terminal based ping pong game.
- [tetris-tui](https://github.com/Axyl1410/tetris-tui) - Terminal Tetris following the Tetris Guideline.
- [texaform](https://github.com/JoshuaPostel/texaform) - Factory game automated by your own code.
- [Thardians](https://gitlab.com/thustle/thardians-rs) - Space Invaders for the terminal.
- [theattyr](https://github.com/orhun/theattyr) - A terminal theater for playing VT100 text art and animations.
- [tic-tac-toe](https://github.com/thomas-mauran/tic-tac-toe) - Terminal-based tic tac toe game.
- [ttysvr](https://github.com/cxreiff/ttysvr) - Screen saver for your terminal.
- [tuiba](https://github.com/Huseynteymurzade28/tuiba) - Game Boy Advance emulator with Kitty/Sixel/iTerm2 graphics and a half-block fallback.
- [wadkeep](https://github.com/ivxvm/wadkeep) - Profile organizer and launcher for Doom engine games, with playthrough stats, level warping and demo recording/playback.
- [WOPR TUI 2026](https://github.com/ankurCES/WOPR_TUI_2026) - A WarGames-inspired Cold War simulation TUI with AI-powered scenarios, DEFCON escalation, and multi-language intelligence intercepts.
- [wordl](https://github.com/palerdot/wordl-rs) - Terminal-based Wordle game. Web like experience with keyboard hints and guess reveal animations.

### 🔬 Science, Math, and Exploration

- [fractouille](https://github.com/PottierLoic/Fractouille) - A simple fractal explorer running in your terminal.
- [gsim-rs](https://github.com/navrajkalsi/gsim-rs) - G-code simulator with volumetric material cutting and machine state display.
- [jOtter](https://github.com/samox73/jotter) - A fast Jupyter notebook TUI with vim keys, inline plots and rendered LaTeX.
- [lpl](https://github.com/SOF3/lpl) - Command-line plotting for real-time CSV and JSON streams.
- [meteo-tui](https://github.com/16arpi/meteo-tui) - French weather app in the command line.
- [numr](https://github.com/nasedkinpv/numr) - A natural language calculator with unit/currency conversions and vim-style keybindings.
- [oeis-tui](https://github.com/hako/oeis-tui) - A TUI and CLI for browsing the On-Line Encyclopedia of Integer Sequences (OEIS) in the terminal.
- [ProteinView](https://github.com/001TMF/ProteinView) - Interactive 3D protein structure viewer.
- [Raijin](https://github.com/MasonStooksbury/Raijin) - A free, simple weather TUI that pulls data without the need for an API key, account, or subscription.
- [ratscad](https://github.com/qewer33/ratscad) - CAD tool for the terminal.
- [Raven-RiscV](https://github.com/Gaok1/Raven-RiscV) - RISC-V simulator and IDE for learning assembly.
- [rsfrac](https://github.com/SkwalExe/rsfrac) - Terminal based fractal explorer, including Mandelbrot, Burning Ship, and Julia.
- [salti](https://github.com/Sam-Sims/salti) - A fast, feature rich multiple sequence alignment browser for FASTA files, built for the terminal.
- [sauva](https://github.com/lusingander/sauva) - Terminal Unicode Explorer.
- [seqsizzle](https://github.com/ChangqingW/SeqSizzle) - A terminal pager for viewing and searching FASTA and FASTQ DNA sequence files.
- [SeqTUI](https://github.com/ranwez-search/SeqTUI) - A terminal-based viewer and command-line toolkit for molecular sequences.
- [tenki](https://github.com/ckaznable/tenki) - A tty-clock with weather effect.
- [termCA](https://github.com/fabiooo4/termCA) - Interactive TUI Cellular Automata simulator.
- [termrain](https://github.com/iorinu/termrain) - Weather forecast and rain radar.
- [tgv](https://github.com/zeqianli/tgv) - A terminal genome browser with Vim-style navigation.
- [tracker](https://github.com/ShenMian/tracker) - A terminal-based real-time satellite tracking and orbit prediction application.
- [trmt](https://github.com/cenonym/trmt) - 2D Turing machine (turmite) simulator.
- [ttymap](https://github.com/Kohei-Wada/ttymap) - Pannable, tiltable 3D world map scriptable with Lua.
- [tur](https://github.com/rezigned/tur) - Language and interpreter for defining and running Turing machines.
- [txm](https://github.com/thatmagicalcat/txm) - Math expression rendering engine.
