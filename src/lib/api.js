import { invoke } from "@tauri-apps/api/core";

const isTauri = typeof window !== 'undefined' && window.__TAURI_INTERNALS__;

/**
 * Scan all repos using repo-sync CLI via Tauri.
 * Falls back to placeholder data outside Tauri.
 */
export async function scanRepos() {
  if (!isTauri) {
    return [
      { path: "/home/user/projects/repo-sync", name: "repo-sync", has_git: true, branch: "main", dirty: false, uncommitted_count: 0, remotes: { origin: ["git@codeberg.org:user/repo-sync.git", "git@gitlab.com:user/repo-sync.git"] }, last_commit: "2 hours ago" },
      { path: "/home/user/projects/my-project", name: "my-project", has_git: true, branch: "develop", dirty: true, uncommitted_count: 3, remotes: { origin: ["git@codeberg.org:user/my-project.git", "git@github.com:user/my-project.git"] }, last_commit: "1 day ago" },
      { path: "/home/user/projects/dotfiles", name: "dotfiles", has_git: true, branch: "main", dirty: false, uncommitted_count: 0, remotes: { origin: ["git@codeberg.org:user/dotfiles.git"] }, last_commit: "3 days ago" },
    ];
  }
  return invoke("scan_repos");
}

/**
 * Get list of branches for a repo.
 */
export async function getBranches(repoPath) {
  if (!isTauri) {
    return ["main", "develop", "feature/test"];
  }
  return invoke("get_branches", { repoPath });
}

/**
 * Get file tree for a repo.
 */
export async function getFileTree(repoPath, refspec) {
  if (!isTauri) {
    return [
      { name: "src", path: "src", kind: "tree" },
      { name: "tests", path: "tests", kind: "tree" },
      { name: "cli.py", path: "cli.py", kind: "blob" },
      { name: "README.md", path: "README.md", kind: "blob" },
    ];
  }
  return invoke("get_file_tree", { repoPath, refspec: refspec || null });
}

/**
 * Get file content.
 */
export async function getFileContent(repoPath, filePath, refspec) {
  if (!isTauri) {
    return `# Placeholder file content\nprint("Hello from ${filePath}")`;
  }
  return invoke("get_file_content", { repoPath, filePath, refspec: refspec || null });
}

/**
 * Get recent commits.
 */
export async function getCommits(repoPath, refspec, limit) {
  if (!isTauri) {
    return [
      { hash: "abc1234", message: "fix: sync remotes correctly", time: "2 hours ago", author: "aor_rex" },
      { hash: "def5678", message: "feat: add pre-flight checks", time: "1 day ago", author: "aor_rex" },
      { hash: "901abcd", message: "chore: update dependencies", time: "3 days ago", author: "aor_rex" },
      { hash: "234efgh", message: "docs: add setup instructions", time: "1 week ago", author: "aor_rex" },
    ];
  }
  return invoke("get_commits", { repoPath, refspec: refspec || null, limit: limit || 30 });
}

/**
 * Switch to a different branch.
 */
export async function switchBranch(repoPath, branch) {
  if (!isTauri) {
    return null;
  }
  return invoke("switch_branch", { repoPath, branch });
}

/**
 * Get sync history (repo-sync history --json format).
 */
export async function getHistory() {
  if (!isTauri) {
    return {
      "repo-sync": {
        codeberg: { time: "2026-04-13T18:08:35", success: true, commit: "" },
        gitlab: { time: "2026-04-13T18:08:35", success: true, commit: "" },
      },
      "trashflix": {
        codeberg: { time: "2026-04-13T17:37:34", success: true, commit: "" },
        gitlab: { time: "2026-04-13T17:37:34", success: true, commit: "" },
      },
    };
  }
  return invoke("get_history");
}

/**
 * Show config (repo-sync config show --json).
 */
export async function configShow() {
  if (!isTauri) {
    return {
      base_directory: "/home/aor_rex/Documents/12Projects",
      tokens: { codeberg: "01b1...c6d3", gitlab: "glpa...vmy6", github: "****" },
      defaults: {
        visibility: "public",
        remote_type: "ssh",
        default_platforms: ["codeberg", "gitlab"],
        commit_message: "auto-sync",
      },
      sync_history: {},
    };
  }
  return invoke("config_show");
}

/**
 * Set token for a platform (repo-sync config set -t TOKEN <platform>).
 */
export async function configSetToken(platform, token) {
  if (!isTauri) {
    return { platform, verified: true, saved: true, message: "Authenticated as 'user'" };
  }
  return invoke("config_set_token", { platform, token });
}

/**
 * Remove token for a platform (repo-sync config remove <platform>).
 */
export async function configRemoveToken(platform) {
  if (!isTauri) {
    return { platform, removed: true };
  }
  return invoke("config_remove_token", { platform });
}

/**
 * Set base directory (repo-sync config dir <path>).
 */
export async function configSetBaseDir(path) {
  if (!isTauri) {
    return { base_directory: path, updated: true };
  }
  return invoke("config_set_base_dir", { path });
}

/**
 * Sync a repo by its scan index (repo-sync sync <index> -p platforms -m message --json).
 */
export async function syncRepo(index, platforms, message) {
  if (!isTauri) {
    return {
      success: true,
      total: 2,
      platforms: {
        codeberg: { success: true, message: "Pushed to codeberg" },
        gitlab: { success: true, message: "Pushed to gitlab" },
      },
    };
  }
  return invoke("sync_repo", { index, platforms, message: message || null });
}

/**
 * Setup a repo (repo-sync setup <index> -p platforms --json).
 */
export async function setupRepo(index, platforms) {
  if (!isTauri) {
    return {
      success: true,
      platforms: {
        codeberg: { success: true, message: "Codeberg repo ready" },
        gitlab: { success: true, message: "GitLab repo ready" },
      },
    };
  }
  return invoke("setup_repo", { index, platforms });
}

/**
 * Set defaults (not directly exposed by CLI — we write to config JSON manually).
 * For now, this is a placeholder — actual implementation needs a Tauri command
 * that writes to ~/.config/repo-sync/config.json
 */
export async function configSetDefaults(defaults) {
  if (!isTauri) {
    return { updated: true };
  }
  // TODO: implement config_set_defaults Tauri command
  console.log('configSetDefaults:', defaults);
  return { updated: true };
}
