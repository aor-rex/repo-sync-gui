import { writable } from 'svelte/store';
import { getFileContent as apiGetFileContent, scanRepos as apiScanRepos } from '$lib/api.js';

export const activeSection = writable('dashboard');
export const selectedRepo = writable(null);
export const selectedFile = writable(null);

// Settings active section
export const settingsSection = writable('tokens');

// Terminal log lines: { text, type: 'info'|'ok'|'fail'|'warn'|'error' }
export const logLines = writable([]);

// History data: { repoName: { platform: { time, success, commit } } }
export const historyData = writable({});

// Config data (loaded from repo-sync config show --json)
export const configData = writable(null); // { base_directory, tokens, defaults }

// Selected repo index in scan output (for sync command)
export const selectedRepoIndex = writable(null);
// Commit message (default: auto-sync)
export const commitMessage = writable('auto-sync');

// Cache
let _repoList = writable([]);
let _repoPathMap = {};
let _repoNameToIndex = {}; // name → scan index
let _scanned = false;

export const repoList = {
  subscribe: _repoList.subscribe
};

export async function ensureRepoScan() {
  if (_scanned) return repoList;
  return doScan();
}

async function doScan() {
  _scanned = true;
  try {
    const data = await apiScanRepos();
    const repos = data.map((repo, i) => {
      _repoPathMap[repo.name] = repo.path;
      _repoNameToIndex[repo.name] = i;
      return { name: repo.name, dirty: repo.dirty, branch: repo.branch || '—' };
    });
    _repoList.set(repos);
  } catch (e) {
    _repoList.set([]);
  }
  return repoList;
}

export async function refreshRepos() {
  _scanned = false;
  _repoPathMap = {};
  _repoNameToIndex = {};
  return doScan();
}

export function getRepoPath(name) {
  return _repoPathMap[name] || null;
}

export function getRepoIndex(name) {
  return _repoNameToIndex[name] ?? null;
}

// When repo changes, clear file and log
selectedRepo.subscribe(v => {
  if (!v) {
    selectedFile.set(null);
    logLines.set([]);
  }
});

export async function getFileContent(repoPath, filePath, refspec) {
  return apiGetFileContent(repoPath, filePath, refspec);
}
