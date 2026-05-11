#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use serde::{Deserialize, Serialize};
use std::process::Command;

// ── Types ──────────────────────────────────────────────────────────────

#[derive(Debug, Serialize, Deserialize)]
struct RepoInfo {
    path: String,
    name: String,
    has_git: bool,
    branch: Option<String>,
    dirty: bool,
    uncommitted_count: u32,
    remotes: Option<serde_json::Value>,
    last_commit: Option<String>,
}

#[derive(Debug, Serialize, Deserialize)]
struct CommitInfo {
    hash: String,
    message: String,
    time: String,
    author: String,
}

#[derive(Debug, Serialize, Deserialize)]
struct TreeNode {
    name: String,
    path: String,
    kind: String, // "tree" or "blob"
}

// ── Commands ───────────────────────────────────────────────────────────

#[tauri::command]
fn scan_repos() -> Result<Vec<RepoInfo>, String> {
    let output = Command::new("repo-sync")
        .arg("scan")
        .arg("--json")
        .output()
        .map_err(|e| format!("Failed to run repo-sync: {}", e))?;

    let stdout = String::from_utf8(output.stdout)
        .map_err(|e| format!("Invalid UTF-8 in output: {}", e))?;

    let repos: Vec<RepoInfo> = serde_json::from_str(&stdout)
        .map_err(|e| format!("Failed to parse JSON: {}", e))?;

    Ok(repos)
}

#[tauri::command]
fn get_branches(repo_path: String) -> Result<Vec<String>, String> {
    let output = Command::new("git")
        .arg("-C")
        .arg(&repo_path)
        .arg("branch")
        .arg("--format=%(refname:short)")
        .output()
        .map_err(|e| format!("Failed to run git branch: {}", e))?;

    let stdout = String::from_utf8(output.stdout)
        .map_err(|e| format!("Invalid UTF-8: {}", e))?;

    Ok(stdout.lines().map(|s| s.to_string()).collect())
}

#[tauri::command]
fn get_file_tree(repo_path: String, _refspec: Option<String>) -> Result<Vec<TreeNode>, String> {
    let mut cmd = Command::new("git");
    cmd.arg("-C").arg(&repo_path)
       .arg("ls-tree")
       .arg("--name-only")
       .arg("-r");

    let refspec = _refspec.unwrap_or_else(|| "HEAD".to_string());
    cmd.arg(&refspec);

    let output = cmd.output()
        .map_err(|e| format!("Failed to run git ls-tree: {}", e))?;

    let stdout = String::from_utf8(output.stdout)
        .map_err(|e| format!("Invalid UTF-8: {}", e))?;

    // Build a tree structure from flat paths
    let mut nodes: Vec<TreeNode> = Vec::new();

    // Add directory entries (unique prefixes)
    let mut dirs = std::collections::HashSet::new();
    for line in stdout.lines() {
        let parts: Vec<&str> = line.split('/').collect();
        if parts.len() > 1 {
            for i in 1..parts.len() {
                let dir_path: String = parts[..i].join("/");
                if dirs.insert(dir_path.clone()) {
                    nodes.push(TreeNode {
                        name: parts[i - 1].to_string(),
                        path: dir_path,
                        kind: "tree".to_string(),
                    });
                }
            }
        }
        nodes.push(TreeNode {
            name: parts.last().unwrap_or(&line).to_string(),
            path: line.to_string(),
            kind: "blob".to_string(),
        });
    }

    // Sort: dirs first, then alphabetically
    nodes.sort_by(|a, b| {
        if a.kind == b.kind {
            a.name.to_lowercase().cmp(&b.name.to_lowercase())
        } else if a.kind == "tree" {
            std::cmp::Ordering::Less
        } else {
            std::cmp::Ordering::Greater
        }
    });

    Ok(nodes)
}

#[tauri::command]
fn get_file_content(repo_path: String, file_path: String, _refspec: Option<String>) -> Result<String, String> {
    let _refspec = _refspec.unwrap_or_else(|| "HEAD".to_string());
    let git_path = format!("{}:{}", _refspec, file_path);

    let output = Command::new("git")
        .arg("-C")
        .arg(&repo_path)
        .arg("show")
        .arg(&git_path)
        .output()
        .map_err(|e| format!("Failed to run git show: {}", e))?;

    String::from_utf8(output.stdout)
        .map_err(|e| format!("Invalid UTF-8: {}", e))
}

#[tauri::command]
fn get_commits(repo_path: String, _refspec: Option<String>, limit: Option<u32>) -> Result<Vec<CommitInfo>, String> {
    let limit = limit.unwrap_or(30);
    let refspec = _refspec.unwrap_or_else(|| "HEAD".to_string());

    let output = Command::new("git")
        .arg("-C")
        .arg(&repo_path)
        .arg("log")
        .arg("--format=%H%x00%h%x00%s%x00%cr%x00%cn")
        .arg(&refspec)
        .arg("-n")
        .arg(limit.to_string())
        .output()
        .map_err(|e| format!("Failed to run git log: {}", e))?;

    let stdout = String::from_utf8(output.stdout)
        .map_err(|e| format!("Invalid UTF-8: {}", e))?;

    let commits: Vec<CommitInfo> = stdout.lines()
        .filter_map(|line| {
            let parts: Vec<&str> = line.split('\0').collect();
            if parts.len() >= 5 {
                Some(CommitInfo {
                    hash: parts[1].to_string(),
                    message: parts[2].to_string(),
                    time: parts[3].to_string(),
                    author: parts[4].to_string(),
                })
            } else {
                None
            }
        })
        .collect();

    Ok(commits)
}

#[tauri::command]
fn switch_branch(repo_path: String, branch: String) -> Result<(), String> {
    Command::new("git")
        .arg("-C")
        .arg(&repo_path)
        .arg("checkout")
        .arg(&branch)
        .output()
        .map_err(|e| format!("Failed to run git checkout: {}", e))?;

    Ok(())
}

#[tauri::command]
fn get_history() -> Result<serde_json::Value, String> {
    let output = Command::new("repo-sync")
        .arg("history")
        .arg("--json")
        .output()
        .map_err(|e| format!("Failed to run repo-sync history: {}", e))?;

    let stdout = String::from_utf8(output.stdout)
        .map_err(|e| format!("Invalid UTF-8: {}", e))?;

    serde_json::from_str(&stdout)
        .map_err(|e| format!("Failed to parse history JSON: {}", e))
}

#[tauri::command]
fn config_show() -> Result<serde_json::Value, String> {
    let output = Command::new("repo-sync")
        .arg("config")
        .arg("show")
        .arg("--json")
        .output()
        .map_err(|e| format!("Failed to run repo-sync config show: {}", e))?;

    let stdout = String::from_utf8(output.stdout)
        .map_err(|e| format!("Invalid UTF-8: {}", e))?;

    serde_json::from_str(&stdout)
        .map_err(|e| format!("Failed to parse config JSON: {}", e))
}

#[tauri::command]
fn config_set_token(platform: String, token: String) -> Result<serde_json::Value, String> {
    let output = Command::new("repo-sync")
        .arg("config")
        .arg("set")
        .arg("-t")
        .arg(&token)
        .arg("--json")
        .arg(&platform)
        .output()
        .map_err(|e| format!("Failed to run repo-sync config set: {}", e))?;

    let stdout = String::from_utf8(output.stdout)
        .map_err(|e| format!("Invalid UTF-8: {}", e))?;

    serde_json::from_str(&stdout)
        .map_err(|e| format!("Failed to parse response JSON: {}", e))
}

#[tauri::command]
fn config_remove_token(platform: String) -> Result<serde_json::Value, String> {
    let output = Command::new("repo-sync")
        .arg("config")
        .arg("remove")
        .arg("--json")
        .arg(&platform)
        .output()
        .map_err(|e| format!("Failed to run repo-sync config remove: {}", e))?;

    let stdout = String::from_utf8(output.stdout)
        .map_err(|e| format!("Invalid UTF-8: {}", e))?;

    serde_json::from_str(&stdout)
        .map_err(|e| format!("Failed to parse response JSON: {}", e))
}

#[tauri::command]
fn config_set_base_dir(path: String) -> Result<serde_json::Value, String> {
    let output = Command::new("repo-sync")
        .arg("config")
        .arg("dir")
        .arg("--json")
        .arg(&path)
        .output()
        .map_err(|e| format!("Failed to run repo-sync config dir: {}", e))?;

    let stdout = String::from_utf8(output.stdout)
        .map_err(|e| format!("Invalid UTF-8: {}", e))?;

    serde_json::from_str(&stdout)
        .map_err(|e| format!("Failed to parse response JSON: {}", e))
}

#[tauri::command]
fn sync_repo(index: u32, platforms: Vec<String>, message: Option<String>) -> Result<serde_json::Value, String> {
    let mut cmd = Command::new("repo-sync");
    cmd.arg("sync").arg(index.to_string());

    if let Some(msg) = &message {
        cmd.arg("-m").arg(msg);
    }

    cmd.arg("-p").arg(platforms.join(",")).arg("--json");

    let output = cmd.output()
        .map_err(|e| format!("Failed to run repo-sync sync: {}", e))?;

    let stdout = String::from_utf8(output.stdout.clone())
        .map_err(|e| format!("Invalid UTF-8: {}", e))?;

    let stderr = String::from_utf8_lossy(&output.stderr);

    if output.status.success() {
        serde_json::from_str(&stdout)
            .map_err(|e| {
                if stdout.trim().is_empty() {
                    format!("No output from sync command. stderr: {}", stderr)
                } else {
                    format!("Failed to parse response JSON: {}\nstderr: {}", e, stderr)
                }
            })
    } else {
        Err(format!("Sync failed (exit {}): {}{}", output.status.code().unwrap_or(-1), stderr, if !stderr.is_empty() { "" } else { &stdout }))
    }
}

#[tauri::command]
fn setup_repo(index: u32, platforms: Vec<String>) -> Result<serde_json::Value, String> {
    let output = Command::new("repo-sync")
        .arg("setup")
        .arg(index.to_string())
        .arg("-p")
        .arg(platforms.join(","))
        .arg("--json")
        .output()
        .map_err(|e| format!("Failed to run repo-sync setup: {}", e))?;

    let stdout = String::from_utf8(output.stdout.clone())
        .map_err(|e| format!("Invalid UTF-8: {}", e))?;

    let stderr = String::from_utf8_lossy(&output.stderr);

    if output.status.success() {
        serde_json::from_str(&stdout)
            .map_err(|e| {
                if stdout.trim().is_empty() {
                    format!("No output from setup command. stderr: {}", stderr)
                } else {
                    format!("Failed to parse response JSON: {}\nstderr: {}", e, stderr)
                }
            })
    } else {
        Err(format!("Setup failed (exit {}): {}{}", output.status.code().unwrap_or(-1), stderr, if !stderr.is_empty() { "" } else { &stdout }))
    }
}

#[tauri::command]
fn greet(name: &str) -> String {
    format!("Hello, {}! You've been greeted from Rust!", name)
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .invoke_handler(tauri::generate_handler![
            greet,
            scan_repos,
            get_branches,
            get_file_tree,
            get_file_content,
            get_commits,
            switch_branch,
            get_history,
            config_show,
            config_set_token,
            config_remove_token,
            config_set_base_dir,
            sync_repo,
            setup_repo,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
