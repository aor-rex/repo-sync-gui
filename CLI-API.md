# repo-sync CLI — API Reference for GUI

> Definitive reference for every command, flag, and JSON output.
> The GUI calls these commands via subprocess. All `--json` output goes to stdout.

---

## Global Invocation

```bash
repo-sync <command> [args...] [--json]
```

No global flags. `--json` / `-j` is per-command.

---

## Config Commands

### `repo-sync config set <platform>`

**Purpose:** Set an API token for a platform.

| Parameter | Type | Flags | Required? | Default | Help |
|---|---|---|---|---|---|
| `platform` | `str` (positional) | — | **Yes** | — | `codeberg`, `gitlab`, or `github` |
| `token` | `str` | `--token`, `-t` | Optional | `None` | API token (interactive prompt if omitted) |
| `--json` | `bool` | `--json`, `-j` | Optional | `false` | Output as JSON |

**JSON mode rules:** `--token` is required (no interactive prompting).

**Output on success:**
```json
{
  "platform": "codeberg",
  "verified": true,
  "saved": true,
  "message": "Authenticated as 'aor-rex'"
}
```

**Output on verification failure:**
```json
{
  "platform": "codeberg",
  "verified": false,
  "saved": false,
  "error": "Token verification failed: HTTP 401"
}
```

**Output on error (unknown platform):**
```json
{
  "error": "Unknown platform: bitbucket"
}
```

**Output on error (token missing in JSON mode):**
```json
{
  "error": "Token required in JSON mode"
}
```

**Exit codes:** 0 on success, 1 on error.

---

### `repo-sync config show`

**Purpose:** Show current configuration (tokens masked).

| Parameter | Type | Flags | Required? | Default | Help |
|---|---|---|---|---|---|
| `--json` | `bool` | `--json`, `-j` | Optional | `false` | Output as JSON |

**Output:**
```json
{
  "base_directory": "/home/aor_rex/Documents/12Projects",
  "tokens": {
    "codeberg": "01b1...c6d3",
    "gitlab": "glpa...vmy6",
    "github": "****"
  },
  "defaults": {
    "visibility": "public",
    "remote_type": "ssh",
    "default_platforms": ["codeberg", "gitlab"],
    "commit_message": "auto-sync"
  },
  "sync_history": {
    "python-training": {
      "codeberg": {"time": "2026-04-14T10:30:00", "success": true, "commit": ""},
      "gitlab": {"time": "2026-04-14T10:30:01", "success": true, "commit": ""}
    }
  }
}
```

**Notes:** Tokens are always masked. `sync_history` may be absent if no syncs have occurred.

**Exit codes:** Always 0.

---

### `repo-sync config remove <platform>`

**Purpose:** Remove a token from configuration.

| Parameter | Type | Flags | Required? | Default | Help |
|---|---|---|---|---|---|
| `platform` | `str` (positional) | — | **Yes** | — | `codeberg`, `gitlab`, or `github` |
| `--json` | `bool` | `--json`, `-j` | Optional | `false` | Output as JSON |

**Output on success (token existed):**
```json
{
  "platform": "github",
  "removed": true
}
```

**Output (no token existed):**
```json
{
  "platform": "github",
  "removed": false
}
```

**Exit codes:** Always 0.

---

### `repo-sync config dir [path]`

**Purpose:** View or set the base directory for repo scanning.

| Parameter | Type | Flags | Required? | Default | Help |
|---|---|---|---|---|---|
| `path` | `str` (positional) | — | Optional | `None` | New base directory path |
| `--json` | `bool` | `--json`, `-j` | Optional | `false` | Output as JSON |

**Output (viewing):**
```json
{
  "base_directory": "/home/aor_rex/Documents/12Projects"
}
```

**Output (setting):**
```json
{
  "base_directory": "/home/user/new-repos",
  "updated": true
}
```

**Output on error (path not found):**
```json
{
  "error": "Directory not found: /nonexistent"
}
```

**Exit codes:** 0 on success, 1 on error.

---

### `repo-sync config edit`

**Purpose:** Open config file in `$VISUAL` / `$EDITOR`.

**No flags. No JSON output.** Opens the editor. If no editor found, prints warning and exits 1.

---

### `repo-sync config path`

**Purpose:** Print the config file path.

**No flags. No JSON output.** Prints `~/.config/repo-sync/config.json`.

---

## Scan & Status

### `repo-sync scan`

**Purpose:** Scan for Git repositories and show their status.

| Parameter | Type | Flags | Required? | Default | Help |
|---|---|---|---|---|---|
| `--dir` | `str` | `--dir`, `-d` | Optional | `None` | Directory to scan (overrides config) |
| `--json` | `bool` | `--json`, `-j` | Optional | `false` | Output as JSON |

**Output:**
```json
[
  {
    "path": "/home/aor_rex/Documents/12Projects/python-training",
    "name": "python-training",
    "has_git": true,
    "branch": "main",
    "dirty": true,
    "uncommitted_count": 1,
    "remotes": {
      "origin": [
        "git@codeberg.org:aor-rex/python-training.git",
        "git@gitlab.com:aor-rex/python-training.git"
      ]
    },
    "last_commit": "2 hours ago"
  },
  {
    "path": "/home/aor_rex/Documents/12Projects/mangahook-web",
    "name": "mangahook-web",
    "has_git": false,
    "branch": null,
    "dirty": false,
    "uncommitted_count": 0,
    "remotes": {},
    "last_commit": null
  }
]
```

**Field descriptions:**
- `has_git`: `true` if `.git` directory exists
- `dirty`: `true` if uncommitted changes exist
- `remotes`: `{remote_name: [url1, url2, ...]}` — array because multi-push can have multiple URLs per remote
- `last_commit`: Relative time string (e.g., "2 hours ago") or `null`

**Exit codes:** Always 0.

---

### `repo-sync status`

**Purpose:** Show repository status dashboard.

| Parameter | Type | Flags | Required? | Default | Help |
|---|---|---|---|---|---|
| `--dir` | `str` | `--dir`, `-d` | Optional | `None` | Directory to scan |
| `--json` | `bool` | `--json`, `-j` | Optional | `false` | Output as JSON |
| `--dirty` | `bool` | `--dirty` | Optional | `false` | Only show repos with uncommitted changes |

**Output:** Same schema as `scan --json`. When `--dirty` is passed, the array only contains repos with `dirty: true`.

**Exit codes:** Always 0.

---

## Sync & Setup

### `repo-sync sync [indices...]`

**Purpose:** Sync repositories to remote platforms (commit + push).

| Parameter | Type | Flags | Required? | Default | Help |
|---|---|---|---|---|---|
| `indices` | `int[]` (positional) | — | Optional | `None` | Repository indices to sync |
| `--all` | `bool` | `--all`, `-a` | Optional | `false` | Sync all repositories |
| `--platforms` | `str` | `--platforms`, `-p` | Optional | `None` | Comma-separated: `codeberg,gitlab,github` |
| `--dry-run` | `bool` | `--dry-run` | Optional | `false` | Preview without making changes |
| `--message` | `str` | `--message`, `-m` | Optional | `None` | Commit message for uncommitted changes |
| `--skip-init` | `bool` | `--skip-init` | Optional | `false` | Skip non-git directories |
| `--verbose` | `bool` | `--verbose`, `-v` | Optional | `false` | Show detailed output |
| `--quiet` | `bool` | `--quiet`, `-q` | Optional | `false` | Minimal output |
| `--json` | `bool` | `--json`, `-j` | Optional | `false` | Output as JSON |

**JSON mode rules:**
- **`--all` or `indices` is required.** Error otherwise.
- **`--platforms` is required.** Error otherwise.
- All interactive prompts are skipped.

**Output on success:**
```json
{
  "total": 2,
  "success": 1,
  "failed": 1,
  "repos": [
    {
      "name": "python-training",
      "success": true,
      "error": null,
      "committed": true,
      "platforms": {
        "codeberg": {"success": true, "message": "Pushed to codeberg"},
        "gitlab": {"success": true, "message": "Pushed to gitlab"}
      }
    },
    {
      "name": "broken-repo",
      "success": false,
      "error": "Failed to push to codeberg: permission denied",
      "committed": false,
      "platforms": {
        "codeberg": {"success": false, "message": "Failed to push to codeberg: permission denied"},
        "gitlab": {"success": true, "message": "Pushed to gitlab"}
      }
    }
  ]
}
```

**Output on dry-run:**
```json
{
  "total": 1,
  "success": 1,
  "failed": 0,
  "repos": [
    {
      "name": "python-training",
      "success": true,
      "error": null,
      "committed": false,
      "platforms": {
        "codeberg": {"success": true, "message": "[DRY RUN] Would push to codeberg"},
        "gitlab": {"success": true, "message": "[DRY RUN] Would push to gitlab"}
      }
    }
  ]
}
```

**Output on error (missing indices):**
```json
{
  "error": "In JSON mode, provide indices or --all"
}
```

**Output on error (missing platforms):**
```json
{
  "error": "In JSON mode, specify --platforms"
}
```

**Exit codes:** 0 on success, 1 on validation errors.

**How pushes work:** Each platform is pushed individually to its URL. The result per platform is independent — one can succeed while another fails.

---

### `repo-sync setup [indices...]`

**Purpose:** Create remote repos and configure git remotes (no commit/push).

| Parameter | Type | Flags | Required? | Default | Help |
|---|---|---|---|---|---|
| `indices` | `int[]` (positional) | — | Optional | `None` | Repository indices to set up |
| `--all` | `bool` | `--all`, `-a` | Optional | `false` | Set up all repositories |
| `--platforms` | `str` | `--platforms`, `-p` | Optional | `None` | Comma-separated: `codeberg,gitlab,github` |
| `--private` | `bool` | `--private` | Optional | `false` | Create repos as private |
| `--remote-type` | `str` | `--remote-type` | Optional | `ssh` | `ssh` or `https` |
| `--json` | `bool` | `--json`, `-j` | Optional | `false` | Output as JSON |

**JSON mode rules:**
- **`--all` or `indices` is required.** Error otherwise.
- **`--platforms` is required.** Error otherwise.

**Output on success:**
```json
{
  "total": 2,
  "repos": [
    {
      "name": "python-training",
      "success": true,
      "error": null,
      "platforms": {
        "codeberg": {"success": true, "message": "Codeberg repo 'python-training' ready"},
        "gitlab": {"success": true, "message": "Gitlab repo 'python-training' ready"}
      },
      "remote_config": {
        "success": true,
        "message": "Remotes already configured for codeberg, gitlab"
      }
    },
    {
      "name": "no-git-folder",
      "success": false,
      "error": "not a git repo",
      "platforms": {},
      "remote_config": null
    }
  ]
}
```

**Output on error (missing indices):**
```json
{
  "error": "In JSON mode, provide indices or --all"
}
```

**Output on error (missing platforms):**
```json
{
  "error": "In JSON mode, specify --platforms"
}
```

**Exit codes:** 0 on success, 1 on validation errors.

---

## History & Version

### `repo-sync history [repo_name]`

**Purpose:** Show sync history.

| Parameter | Type | Flags | Required? | Default | Help |
|---|---|---|---|---|---|
| `repo_name` | `str` (positional) | — | Optional | `None` | Filter to specific repo |
| `--json` | `bool` | `--json`, `-j` | Optional | `false` | Output as JSON |

**Output (all history):**
```json
{
  "python-training": {
    "codeberg": {"time": "2026-04-14T10:30:00", "success": true, "commit": ""},
    "gitlab": {"time": "2026-04-14T10:30:01", "success": true, "commit": ""}
  },
  "trashflix": {
    "codeberg": {"time": "2026-04-13T15:00:00", "success": false, "commit": "auto-sync"}
  }
}
```

**Output (filtered to one repo):**
```json
{
  "codeberg": {"time": "2026-04-14T10:30:00", "success": true, "commit": ""},
  "gitlab": {"time": "2026-04-14T10:30:01", "success": true, "commit": ""}
}
```

**Output (no history):**
```json
{
  "error": "no history found"
}
```

**Exit codes:** Always 0.

---

### `repo-sync version`

**Purpose:** Show version.

| Parameter | Type | Flags | Required? | Default | Help |
|---|---|---|---|---|---|
| `--json` | `bool` | `--json`, `-j` | Optional | `false` | Output as JSON |

**Output:**
```json
{
  "name": "repo-sync",
  "version": "1.0.1"
}
```

**Exit codes:** Always 0.

---

## Git Commands (direct, not via repo-sync CLI)

The GUI may call these directly for file tree, commits, and branch operations.

### List branches
```bash
git -C /path/to/repo branch --format='%(refname:short)'
```
**Output:**
```
main
develop
feature-x
```

### Switch branch
```bash
git -C /path/to/repo checkout develop
```

### Recent commits (JSON lines)
```bash
git -C /path/to/repo log -10 --format='{"hash":"%h","message":"%s","time":"%cr"}'
```
**Output:**
```
{"hash":"abc1234","message":"auto-sync","time":"2 hours ago"}
{"hash":"def5678","message":"fix remote","time":"1 day ago"}
```

### File tree
```bash
git -C /path/to/repo ls-tree --name-only -r HEAD
```
**Output:**
```
app/__init__.py
app/cli.py
app/core/config.py
README.md
```

### File content
```bash
git -C /path/to/repo show HEAD:path/to/file.py
```
**Output:** Raw file content.

### Uncommitted changes
```bash
git -C /path/to/repo status --porcelain
```
**Output:**
```
 M app/cli.py
?? new-file.py
```
- ` M` = modified
- `??` = untracked
- `M ` = staged

### Uncommitted diff
```bash
git -C /path/to/repo diff
```
**Output:** Unified diff of unstaged changes.

---

## Quick Reference Card

| Command | JSON? | Required in JSON mode | Exit |
|---|---|---|---|
| `config set <platform>` | `--json` | `-t <token>` required | 0/1 |
| `config show` | `--json` | — | 0 |
| `config remove <platform>` | `--json` | — | 0 |
| `config dir [path]` | `--json` | `path` must exist | 0/1 |
| `config edit` | N/A | — | 0/1 |
| `config path` | N/A | — | 0 |
| `scan` | `--json` | — | 0 |
| `status` | `--json` | — | 0 |
| `sync [indices...]` | `--json` | `--all`/indices + `-p platforms` | 0/1 |
| `setup [indices...]` | `--json` | `--all`/indices + `-p platforms` | 0/1 |
| `history [repo]` | `--json` | — | 0 |
| `version` | `--json` | — | 0 |

## Patterns for GUI Integration

1. **All JSON output** goes to stdout. Parse it with `JSON.parse()`.
2. **Error responses** always have an `"error"` key: `{"error": "message"}`.
3. **Success responses** never have an `"error"` key (or it is `null`).
4. **Exit code 1** means a validation or execution error. Exit code 0 means success (or "nothing found").
5. **`sync` and `setup`** require explicit arguments in JSON mode — no interactive fallback.
6. **Per-platform results** in `sync` are independent — check each `platforms.<name>.success` individually.
7. **Tokens** are always masked in `config show --json`. Never log or display raw tokens.
8. **`config edit` and `config path`** have no `--json` flag — handle them separately in the GUI.
