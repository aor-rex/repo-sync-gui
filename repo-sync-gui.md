# repo-sync-gui — Project Plan

## Overview
A modern desktop GUI application for managing, viewing, and syncing Git repositories to Codeberg, GitLab, and GitHub. Backed by the `repo-sync` Python CLI.

---

## Tech Stack

| Layer | Technology |
|---|---|
| Frontend | Svelte 5 + SvelteKit (SSR prerendered) |
| Backend | Tauri 2 (Rust) |
| Python integration | CLI subprocess calls (`repo-sync scan --json`, `repo-sync sync`, etc.) |
| Styling | CSS custom properties, flexbox 3-column layout |
| Packaging | Tauri bundler (single binary ~5-10 MB) |
| Icons | Custom inline SVG components |
| State | Svelte `writable` stores |
| Routing | SvelteKit file-based routing, dynamic routes for repo detail |

---

## Architecture

```
repo-sync-gui/
├── src-tauri/                          ← Rust backend (Tauri)
│   ├── src/
│   │   ├── main.rs                     ← Tauri entry point
│   │   └── lib.rs                      ← Tauri commands (scan, git ops, sync, setup, config)
│   ├── Cargo.toml
│   ├── build.rs
│   ├── capabilities/
│   ├── icons/
│   └── tauri.conf.json
├── src/                                ← SvelteKit frontend
│   ├── app.html                        ← Shell HTML
│   ├── app.css                         ← CSS @import chain
│   ├── css/
│   │   ├── theme.css                   ← CSS custom properties (coral accent)
│   │   ├── reset.css                   ← minimal reset
│   │   ├── layout.css                  ← 3-column layout
│   │   └── components.css              ← buttons, badges, cards, tables, inputs
│   ├── lib/
│   │   ├── stores/
│   │   │   └── navigation.svelte.js    ← activeSection, selectedRepo, selectedFile,
│   │   │                               ← selectedRepoIndex, logLines, commitMessage,
│   │   │                               ← historyData, configData, settingsSection,
│   │   │                               ← repoList cache + getRepoIndex
│   │   ├── api.js                      ← Tauri invoke wrappers with browser fallback
│   │   └── components/
│   │       ├── ActivityBar.svelte      ← 48px icon strip (top: Dashboard/Repos/History, bottom: Settings/Logo)
│   │       ├── SidePanel.svelte        ← Contextual panel (repo list, file tree, log, commit)
│   │       ├── BranchPicker.svelte     ← Branch dropdown
│   │       ├── FileTree.svelte         ← Recursive expandable file tree
│   │       ├── TreeNode.svelte         ← Recursive folder component (collapsible)
│   │       ├── CodeViewer.svelte       ← File content with line numbers
│   │       ├── CommitList.svelte       ← Commits with hash copy + external link
│   │       └── icons/                  ← SVG icon components
│   └── routes/
│       ├── +layout.js                  ← prerender = true (static pages)
│       ├── +layout.svelte              ← ActivityBar + conditional SidePanel + <slot />
│       ├── +page.svelte                ← Welcome screen with "Open Dashboard" button
│       ├── dashboard/
│       │   └── +page.svelte            ← Repo table with search, sync all, refresh
│       ├── repos/
│       │   └── +page.svelte            ← Code viewer + commit list (when repo selected)
│       ├── history/
│       │   └── +page.svelte            ← History timeline (CLI format: per repo → per platform)
│       └── settings/
│           └── +page.svelte            ← Pre-flight check + config form
├── static/                             ← Static assets (favicon, CSS copies)
├── build/                              ← Production build output
├── CLI-API.md                          ← CLI API reference
├── package.json
└── repo-sync-gui.md                    ← this file
```

---

## UI Design

### Layout — VS Code-style three-column
```
┌─────┬──────────────────┬──────────────────────────────────┐
│ Act │ Side Panel        │ Main Content                    │
│ Bar │ (240px, resize)   │                                 │
│     │                   │                                 │
│ [⌂] │ DASHBOARD          │ Dashboard                       │
│ [📁]│ [Search___]  5/5   │ [Sync all] [↻] [Filter...]     │
│ [◷] │                   │                                 │
│     │ 📁 repo-sync       │ Name     Branch  Status  ...   │
│     │ 📁 my-project ●    │ repo-s.  main    ● Synced  ... │
│     │                   │                                 │
│     │                   │                                 │
│     │                   │                                 │
│ [⚙]│                   │                                 │
│ [⬡]│                   │                                 │
└─────┴──────────────────┴──────────────────────────────────┘

When repo selected in SidePanel:
┌─────┬──────────────────┬──────────────────────────────────┐
│ Act │ Side Panel        │ Main Content                    │
│ Bar │                   │                                 │
│ [⌂] │ ← repo-sync [Sync][Setup] │ cli.py                  │
│ [📁]│ [branch ▼]       │ ┌──────────────────────────┐    │
│ [◷] │ 📂 src/           │ │ 1  import sys            │    │
│     │ 📄 cli.py         │ │ 2  def main():           │    │
│     │                   │ └──────────────────────────┘    │
│     │ ════════════════ ← drag splitter ↑                  │
│     │ ── Log ───────── │                                 │
│     │ > $ repo-sync... │ Commit message                  │
│     │ ✓ Codeberg       │ auto-sync                       │
│     │ ════════════════ ← drag splitter ↑                  │
│     │ [auto-sync    ]✓ │                                 │
│     │                   │ ── Commits ──────────────────   │
│     │                   │ abc12  fix sync  2h ago  →     │
│ [⚙]│                   │                                 │
│ [⬡]│                   │                                 │
└─────┴──────────────────┴──────────────────────────────────┘
```

- **Activity Bar** (48px): Top — Dashboard/Repos/History. Bottom — Settings/Logo. Icon-only, hover tooltips, coral active indicator, flexible spacer between.
- **Side Panel** (240px, resizable 160-500px): Contextual per section.
  - **Dashboard/History/Settings**: Shows relevant quick list or placeholder
  - **Repos (no selection)**: Repo list with search + dirty badges
  - **Repos (repo selected)**: Branch picker → file tree → draggable splitter → terminal log → draggable splitter → commit message input
- **Main Content**: Welcome screen / Dashboard table / code viewer + commits / settings form / history timeline

### Activity Bar Order (top → bottom)
1. ⌂ Dashboard
2. 📁 Repositories
3. ◷ History
4. *(flexible spacer)*
5. ⚙ Settings
6. ⬡ Logo (coral hex)

### Color Scheme

Flat colors only. No gradients.

```
Dark theme (default):
  bg:            #0f1115    ← near-black, slightly blue
  activity-bar:  #16181d    ← activity bar background
  side-panel:    #181a1f    ← side panel background
  surface:       #1e2128    ← cards, panels, inputs
  border:        #2a2d35    ← dividers, edges
  text:          #e4e6eb    ← soft white
  muted:         #6b7280    ← secondary text
  accent:        #e05555    ← coral red (brand color)
  accent-hover:  #e86666
  accent-bg:     rgba(224, 85, 85, 0.08)
  success:       #4ade80    ← green
  warning:       #facc15    ← yellow
  error:         #ef4444    ← red
  info:          #60a5fa    ← blue (used sparingly)
```

### Typography
- System font stack: `-apple-system, BlinkMacSystemFont, "Segoe UI", Roboto, sans-serif`
- Monospace: `"JetBrains Mono", "Fira Code", monospace` (for code, file tree, log)

### Icons
- Custom inline SVG components (no external library)
- Activity bar: Dashboard (grid), Repos (folder), History (clock), Settings (gear)
- File tree: colored dots per file type (PY=#3572A5, JS=#f7df1e, TS=#3178c6, etc.)

---

## Development Phases

### Phase 1: Foundation ✅ COMPLETED
- [x] Install `repo-sync` CLI (v1.0.1 verified)
- [x] Scaffold Tauri + SvelteKit project
- [x] Update project metadata (name: `repo-sync-gui`, identifier: `com.aor_rex.repo-sync-gui`, window 1100x700)
- [x] Rust backend with placeholder Tauri commands
- [x] CSS theme system (theme, reset, layout, components)
- [x] ActivityBar component (48px, icon-only, coral active, hover tooltips)
- [x] SidePanel component (contextual per section, resizable 160-500px)
- [x] Page routes (Welcome, Dashboard, Repos, History, Settings)
- [x] Layout wiring (ActivityBar + conditional SidePanel + slot)
- [x] SvelteKit prerender strategy (SSR enabled, static .html per route)
- [x] Design iteration: VS Code Activity Bar + coral brand color
- [x] Welcome screen with branding and "Open Dashboard" button

### Phase 2: Dashboard ✅ COMPLETED (Tested in Tauri)
- [x] Tauri backend `scan_repos` command → `repo-sync scan --json`
- [x] JS API wrapper with Tauri environment detection (browser fallback)
- [x] Dashboard repo table: Name, Branch, Status, Codeberg, GitLab, GitHub, Last commit
- [x] Color-coded status dots (green/yellow/red/grey with subtle glow)
- [x] SVG platform checkmarks (polyline ✓) / dashes
- [x] Search bar with real-time filter + match count
- [x] Loading / error / empty states
- [x] **Sync all** button (coral, with loading spinner)
- [x] **Refresh** button (next to sync all, re-scans repos, busts cache)
- [x] Clickable rows → navigate to repos section with repo selected + scan index
- [x] Prerendered HTML contains full layout
- [x] Build: `npm run build` succeeds
- [x] **Dashboard caching**: Scans once, caches forever, instant on return visits
- [x] **Repo index mapping**: Maps repo names to CLI scan indices for sync/setup commands
- [x] **Tested in Tauri**: Real `repo-sync scan --json` data displays correctly

### Phase 3: Repo Detail ✅ COMPLETED (Tested in Tauri)
- [x] Branch picker component (dropdown with SVG branch icon, checkmark on active)
- [x] File tree component (recursive, collapsible `<details>` folders, colored dots)
- [x] TreeNode recursive component (open/closed folder icons, rotating chevron)
- [x] Code viewer component (line numbers, file name header, copy button)
- [x] Commit list component (hash click-to-copy, message, time, author, expandable)
- [x] "View on platform" external link per commit
- [x] Tauri backend: `get_branches`, `get_file_tree`, `get_file_content`, `get_commits`, `switch_branch`
- [x] Wiring: all components wired into repos page
- [x] Terminal log section in SidePanel (color-coded lines: ✓/✗/!/> )
- [x] Commit message input in SidePanel (default "auto-sync", shared store)
- [x] Commit message display under code viewer in main area
- [x] Back navigation (← button in SidePanel header)
- [x] Slow loading indicator ("Loading large repo…" after 2 seconds)
- [x] **Draggable section splitters**: File tree ↔ Log ↔ Commit, drag UP to grow section, DOWN to shrink
- [x] **Independent scrollable containers**: File tree (flex:1), Log (fixed height), Commit (fixed height) — each scrolls independently
- [x] **Sync response parsing**: Correctly reads `result.repos[0].platforms` from CLI JSON output
- [x] **Setup response parsing**: Correctly reads `result.repos[0].platforms` + `result.repos[0].remote_config` from CLI JSON
- [x] **Smart error messages**: Detects "nothing to commit", auth failures, git errors, shows helpful fix suggestions
- [x] **Tested in Tauri**: Real git data (file trees, commits, branches) displays correctly
- [x] **Tested in Tauri**: Sync command logs per-platform results to terminal log
- [x] **Tested in Tauri**: Setup command logs results to terminal log

#### ❌ Phase 3 not yet
- [ ] "View all branches" modal for many branches
- [ ] Syntax highlighting for code viewer (currently plain monospace)

### Phase 4: Actions (Week 4)

#### ✅ Tauri commands implemented
- [x] `sync_repo(index, platforms, message)` → `repo-sync sync <index> -p platforms -m message --json`
- [x] `setup_repo(index, platforms)` → `repo-sync setup <index> -p platforms --json`
- [x] `get_history()` → `repo-sync history --json`
- [x] `config_show()` → `repo-sync config show --json`
- [x] `config_set_token(platform, token)` → `repo-sync config set -t TOKEN platform --json`
- [x] `config_remove_token(platform)` → `repo-sync config remove platform --json`
- [x] `config_set_base_dir(path)` → `repo-sync config dir path --json`
- [x] All commands return raw CLI JSON responses, frontend parses correctly

#### ✅ UI placeholders done
- [x] Sync/Setup buttons in SidePanel header (per repo, with loading spinners)
- [x] Sync all button in Dashboard toolbar
- [x] Settings page with pre-flight check UI + config form
- [x] Pre-flight: "Run checks" button, results with ✓/✗ indicators
- [x] Settings form: Base directory + browse, default platforms, visibility, remote type

#### ✅ Config integration
- [x] Token add flow: "+" button → select platform → input token → verify → confirm → saves to config
- [x] Token remove: "Remove" button → calls CLI `config remove` → reloads config
- [x] Token display: Masked as `••••••••` from real `config show --json` data
- [x] Base directory: Loaded from config, editable with Save button
- [x] Defaults: Platform checkboxes, visibility, remote type — loaded from config
- [x] Settings SidePanel: Clickable items (Tokens/Base Dir/Defaults/Pre-flight) → highlights active section

#### ❌ Phase 4 not yet
- [ ] Platform selection dialog when syncing (if not default platforms)
- [ ] Sync history recording (automatic after each sync)
- [ ] Full `configSetDefaults` — needs a new Tauri command that writes to config JSON
- [ ] Settings auto-save on change (currently requires explicit Save button)

### Phase 5: Polish (Week 5)

#### ❌ Not yet implemented
- [ ] Sync history page — timeline of all syncs: repo, platform, time, success/fail
- [ ] Filter history by repo
- [ ] Last sync time shown on dashboard
- [ ] Theme toggle — dark/light, system detection, persist preference
- [ ] View on platform — click platform icon opens repo in browser
- [ ] Error handling — loading states, error toasts, retry mechanisms
- [ ] Dirty indicator — visual badge on repos with uncommitted changes
- [ ] View diff before syncing
- [ ] Init repo — `git init` + initial commit for non-git folders

### Phase 6: Release (Week 6)

#### ❌ Not yet
- [ ] CLI detection on app startup
- [ ] Packaging for Linux (AppImage, deb, rpm)
- [ ] Packaging for Windows (NSIS), Mac (.app + .dmg)
- [ ] Installer scripts
- [ ] Documentation
- [ ] Performance audit: launches <2s, dashboard instant, pre-flight <3s

---

## New Features Added (Highlighted)

### 🟢 **ActivityBar Reorder**
- Dashboard/Repos/History at top, Settings/Logo at bottom
- Flexible spacer (`flex: 1`) between navigation and footer icons

### 🟢 **Draggable Section Splitters**
- Two VS Code-style splitters in SidePanel: File Tree ↔ Log, Log ↔ Commit
- Drag UP to grow a section, DOWN to shrink it
- Visible grip lines highlight to coral on hover
- Log: 60-350px range, Commit: 36-150px range

### 🟢 **Independent Scrollable Containers**
- File tree: `flex: 1; min-height: 0` — fills remaining space, scrolls
- Log section: `flex-shrink: 0; overflow-y: auto` — fixed height, scrolls
- Commit section: `flex-shrink: 0; overflow-y: auto` — fixed height, scrolls

### 🟢 **Dashboard Caching**
- Module-level cache survives SPA navigation
- Scans once on first load, instant on return
- Refresh button explicitly busts cache and re-scans

### 🟢 **Repo Index Mapping**
- Stores scan index per repo name (`_repoNameToIndex` map)
- Dashboard click passes correct numeric index to SidePanel
- Sync/Setup commands use numeric indices (matching CLI spec)

### 🟢 **Smart Sync Error Handling**
- Detects "working tree clean" (committed=false, platforms empty) → friendly warning
- Detects auth/token failures → suggests running `config set`
- Detects "not a git repo" → clear error
- Detects "Git command failed" → strips noisy CLI output, shows relevant part
- Logs per-platform results individually with ✓/✗

### 🟢 **Welcome Screen**
- Replaces redirect with proper landing page
- Coral hex logo + description + "Open Dashboard" button

### 🟢 **Full CLI API Integration**
- All Tauri commands call real CLI with `--json` flag
- Response parsing matches exact CLI output format from CLI-API.md
- `sync_repo` reads `result.repos[0].platforms`
- `setup_repo` reads `result.repos[0].platforms` + `result.repos[0].remote_config`
- `get_history` reads `repo-sync history --json` format
- `config_show` reads full config with masked tokens

### 🟢 **Settings Config Integration**
- Loads real config on mount via `configShow()`
- Token add/remove → writes to actual config file via CLI
- Base directory → `configSetBaseDir(path)`
- Settings SidePanel clickable → highlights active section in main area

### 🟢 **Log Scroll Direction Fix**
- Inverted drag math: `height = startHeight - (currentY - dragStartY)`
- Drag UP → section grows (intuitive VS Code behavior)

---

## Data Flow

```
User clicks "Sync" on a repo
  ↓
SidePanel: handleConfirmSync() → invoke('sync_repo', { index, platforms, message })
  ↓
Tauri: Command::new("repo-sync").args(["sync", index.to_string(), "-p", "codeberg,gitlab", "-m", msg, "--json"])
  ↓
Python CLI: runs sync, outputs JSON result
  ↓
Tauri: parses JSON, returns to frontend
  ↓
Frontend: reads result.repos[0].platforms, updates logLines store with ✓/✗ per platform
  ↓
Frontend: reloads history via getHistory(), updates historyData store
```

### Key CLI commands used:
- `repo-sync scan --json` → list all repos
- `repo-sync sync <index> -p platforms -m message --json` → sync (index-based)
- `repo-sync setup <index> -p platforms --json` → setup remotes (index-based)
- `repo-sync history --json` → sync history (all repos or per-repo filter)
- `repo-sync config show --json` → show config (tokens masked, defaults, history)
- `repo-sync config set -t TOKEN platform --json` → set/verify token
- `repo-sync config remove platform --json` → remove token
- `repo-sync config dir path --json` → set base directory
- `git -C <dir> branch --format='%(refname:short)'` → list branches
- `git -C <dir> checkout <branch>` → switch branch
- `git -C <dir> log --format=%H%x00%h%x00%s%x00%cr%x00%cn` → commits
- `git -C <dir> ls-tree --name-only -r HEAD` → file tree
- `git -C <dir> show HEAD:path/to/file` → file content

---

## Install

```bash
uv tool install git+https://gitlab.com/aor-rex/repo-sync.git
# or
uv tool install git+https://codeberg.org/aor-rex/repo-sync.git
```

---

## Development

```bash
# Dev mode (frontend only, browser at localhost:1420)
npm run dev          # Vite dev server
npm run build        # Production build → build/
npm run preview      # Preview production build at localhost:4173

# Tauri (native window — fully working)
cargo tauri dev      # Dev mode with hot reload
cargo tauri build    # Production binary
```

---

## Decisions Made

| Decision | Choice |
|---|---|
| Frontend | **Svelte 5** with SvelteKit + Vite |
| Distribution | **CLI required** for now, bundled sidecar in future |
| Target OS | **Linux** (primary) |
| Tauri | **Fully working** — `cargo tauri dev` runs without crashes |
| Layout | **VS Code-style 3-column** (Activity Bar + Side Panel + Main) |
| Accent color | **Coral red `#e05555`** (replaced amber `#e8913a`) |
| Activity Bar | **Top**: Dashboard/Repos/History — **Bottom**: Settings/Logo (flexible spacer between) |
| Side panel | **SidePanel.svelte** (240px, resizable, contextual per section) |
| SidePanel sections | **3 independent containers**: File tree (flex:1) + Log (draggable) + Commit (draggable) |
| State | **Svelte writable stores** (activeSection, selectedRepo, selectedFile, selectedRepoIndex, logLines, commitMessage, historyData, configData, settingsSection) |
| Prerender | **SSR enabled** — every route generates `.html` with full content |
| Icons | **Custom inline SVG** (no icon library dependency) |
| File tree | **Recursive `<details>` elements** with rotating chevrons |
| Terminal log | **Inlined in SidePanel** below file tree, color-coded lines, independent scroll |
| Refresh | **Dashboard toolbar** (not Activity Bar) |
| Sync/Setup | **Index-based** (not path-based) — matches CLI spec exactly |
| Error handling | **Smart detection** of common failures (auth, clean tree, git errors) with fix suggestions |
| Welcome screen | **Landing page** instead of instant redirect — branding + "Open Dashboard" button |
| Config integration | **Real CLI calls** — tokens, base dir, defaults all read/written via CLI |
| Splitter drag | **Inverted delta**: drag UP → section grows, drag DOWN → section shrinks |
