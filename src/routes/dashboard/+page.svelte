<svelte:head>
  <title>Dashboard — repo-sync</title>
</svelte:head>

<script>
  import { onMount } from 'svelte';
  import { goto } from '$app/navigation';
  import { activeSection, selectedRepo, ensureRepoScan, refreshRepos, repoList, getRepoPath, selectedRepoIndex } from '$lib/stores/navigation.svelte.js';
  import { scanRepos } from '$lib/api.js';

  // Module-level cache — survives SPA navigation, never expires unless refreshed
  let cachedRepos = [];
  let cachedRepoPathMap = {};
  let cacheLoaded = false;

  let repos = [];
  let loading = true;
  let error = null;
  let search = '';
  let syncing = false;
  let refreshing = false;
  let repoPathMap = {};

  async function syncAll() {
    if (syncing) return;
    syncing = true;
    try {
      // TODO: wire up Tauri command: invoke('sync_all')
      console.log('Sync all repos');
    } finally {
      syncing = false;
    }
  }

  async function handleRefresh() {
    if (refreshing) return;
    refreshing = true;
    try {
      // Bust cache and re-scan
      cacheLoaded = false;
      cachedRepos = [];
      cachedRepoPathMap = {};
      await refreshRepos();
      const data = await scanRepos();
      repos = data.map(repo => ({
        name: repo.name,
        branch: repo.branch || '—',
        status: getStatus(repo),
        codeberg: hasPlatform(repo, 'codeberg'),
        gitlab: hasPlatform(repo, 'gitlab'),
        github: hasPlatform(repo, 'github'),
        lastCommit: repo.last_commit || '—',
      }));
      repoPathMap = {};
      for (const repo of data) {
        if (repo.path) repoPathMap[repo.name] = repo.path;
      }
      cachedRepos = repos;
      cachedRepoPathMap = repoPathMap;
      cacheLoaded = true;
    } finally {
      refreshing = false;
    }
  }

  $: filteredRepos = repos.map((r, i) => ({ ...r, _index: repoIndexMap[r.name] || 0 })).filter(r =>
    r.name.toLowerCase().includes(search.toLowerCase())
  );

  // Map repo names to scan indices
  let repoIndexMap = {};

  function goToRepo(name, index) {
    const path = getRepoPath(name);
    selectedRepo.set({ name, path });
    if (index !== undefined) selectedRepoIndex.set(index);
    activeSection.set('repos');
    goto('/repos');
  }

  const statusMeta = {
    synced:  { label: 'Synced',   color: 'var(--success)' },
    dirty:   { label: 'Dirty',    color: 'var(--warning)' },
    'no-remote': { label: 'No remote', color: 'var(--error)' },
    'not-init':  { label: 'Not init',  color: 'var(--muted)' },
  };

  function getStatus(repo) {
    if (!repo.has_git) return 'not-init';
    if (repo.dirty) return 'dirty';
    const remotes = repo.remotes;
    if (!remotes || Object.keys(remotes || {}).length === 0) return 'no-remote';
    return 'synced';
  }

  function hasPlatform(repo, platform) {
    const remotes = repo.remotes || {};
    const urls = Object.values(remotes).flat();
    return urls.some(u => u.includes(platform));
  }

  onMount(async () => {
    // Use cache if loaded — instant display
    if (cacheLoaded) {
      repos = cachedRepos;
      repoPathMap = cachedRepoPathMap;
      loading = false;
      return;
    }

    // First load — scan once, cache forever
    try {
      await ensureRepoScan();
      const data = await scanRepos();
      const result = data.map((repo, i) => {
        repoIndexMap[repo.name] = i;
        return {
          name: repo.name,
          branch: repo.branch || '—',
          status: getStatus(repo),
          codeberg: hasPlatform(repo, 'codeberg'),
          gitlab: hasPlatform(repo, 'gitlab'),
          github: hasPlatform(repo, 'github'),
          lastCommit: repo.last_commit || '—',
        };
      });
      repos = result;
      repoPathMap = {};
      for (const repo of data) {
        if (repo.path) repoPathMap[repo.name] = repo.path;
      }
      // Persist cache
      cachedRepos = repos;
      cachedRepoPathMap = repoPathMap;
      cacheLoaded = true;
      loading = false;
    } catch (e) {
      error = e;
      repos = [];
      loading = false;
    }
  });
</script>

<div class="main-header">
  <h1>Dashboard</h1>
  <p>Overview of all repositories</p>
</div>

{#if loading}
  <p class="loading">Scanning repos…</p>
{:else if error}
  <div class="error-box">
    <p><strong>Failed to scan repos</strong></p>
    <p class="error-msg">{error}</p>
  </div>
{:else if repos.length === 0}
  <div class="empty-box">
    <p>No repositories found. Set a base directory in Settings.</p>
  </div>
{:else}
  <div class="toolbar">
    <button class="btn btn-primary" on:click={syncAll} disabled={syncing}>
      {#if syncing}
        <svg class="spinner" viewBox="0 0 16 16" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round">
          <path d="M1.5 8a6.5 6.5 0 1 1 1.76 4.47"/>
        </svg>
        Syncing…
      {:else}
        Sync all
      {/if}
    </button>
    <button class="btn" on:click={handleRefresh} disabled={refreshing} title="Refresh repo list">
      {#if refreshing}
        <svg class="spinner" viewBox="0 0 16 16" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round">
          <path d="M1.5 8a6.5 6.5 0 1 1 1.76 4.47"/>
        </svg>
      {:else}
        <svg viewBox="0 0 16 16" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round" width="14" height="14">
          <path d="M1.5 8a6.5 6.5 0 1 1 1.76 4.47"/>
          <polyline points="0.5 10.5 1.5 12.5 3.5 12"/>
        </svg>
      {/if}
    </button>
    <input
      type="text"
      class="input search"
      placeholder="Filter repos…"
      bind:value={search}
      autocomplete="off"
      spellcheck="false"
    />
    {#if search}
      <span class="count">{filteredRepos.length}/{repos.length}</span>
    {/if}
  </div>

  {#if filteredRepos.length === 0}
    <div class="empty-box">
      <p>No repos match "{search}"</p>
    </div>
  {:else}
    <div class="table-wrap">
      <table>
        <thead>
          <tr>
            <th>Name</th>
            <th>Branch</th>
            <th>Status</th>
            <th>Codeberg</th>
            <th>GitLab</th>
            <th>GitHub</th>
            <th>Last commit</th>
          </tr>
        </thead>
        <tbody>
          {#each filteredRepos as repo}
            <tr class="clickable" on:click={() => goToRepo(repo.name, repo._index)}>
              <td class="name">{repo.name}</td>
              <td class="branch">{repo.branch}</td>
              <td>
                <span class="status" style="--dot-glow: {statusMeta[repo.status].color}30; color: {statusMeta[repo.status].color}">
                  <span class="dot" style="background: {statusMeta[repo.status].color}"></span>
                  {statusMeta[repo.status].label}
                </span>
              </td>
              <td class="platform">
                {#if repo.codeberg}
                  <svg class="check" viewBox="0 0 16 16" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round">
                    <polyline points="3 8 7 12 13 4"/>
                  </svg>
                {:else}
                  <svg class="dash" viewBox="0 0 16 16" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round">
                    <line x1="5" y1="8" x2="11" y2="8"/>
                  </svg>
                {/if}
              </td>
              <td class="platform">
                {#if repo.gitlab}
                  <svg class="check" viewBox="0 0 16 16" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round">
                    <polyline points="3 8 7 12 13 4"/>
                  </svg>
                {:else}
                  <svg class="dash" viewBox="0 0 16 16" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round">
                    <line x1="5" y1="8" x2="11" y2="8"/>
                  </svg>
                {/if}
              </td>
              <td class="platform">
                {#if repo.github}
                  <svg class="check" viewBox="0 0 16 16" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round">
                    <polyline points="3 8 7 12 13 4"/>
                  </svg>
                {:else}
                  <svg class="dash" viewBox="0 0 16 16" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round">
                    <line x1="5" y1="8" x2="11" y2="8"/>
                  </svg>
                {/if}
              </td>
              <td class="commit">{repo.lastCommit}</td>
            </tr>
          {/each}
        </tbody>
      </table>
    </div>
  {/if}
{/if}

<style>
  .main-header { margin-bottom: 20px; }
  .main-header h1 { font-size: 1.4rem; font-weight: 600; color: var(--text); letter-spacing: -0.01em; }
  .main-header p { color: var(--muted); font-size: 0.85rem; margin-top: 2px; }
  .loading { color: var(--muted); font-size: 0.85rem; }
  .error-box { background: var(--surface); border: 1px solid var(--error); border-radius: 6px; padding: 14px 18px; }
  .error-box strong { color: var(--error); font-size: 0.9rem; }
  .error-msg { color: var(--muted); font-size: 0.8rem; margin-top: 4px; font-family: var(--font-mono); }
  .empty-box { background: var(--surface); border: 1px solid var(--border); border-radius: 6px; padding: 14px 18px; color: var(--muted); font-size: 0.85rem; }
  .toolbar { display: flex; align-items: center; gap: 10px; margin-bottom: 12px; }
  .toolbar .search { width: 240px; }
  .count { font-size: 0.75rem; color: var(--muted); }
  .btn { display: inline-flex; align-items: center; gap: 6px; padding: 6px 14px; font-size: 0.8rem; font-weight: 500; border-radius: 4px; border: 1px solid var(--border); background: var(--surface); color: var(--text); cursor: pointer; transition: background 0.15s, border-color 0.15s; }
  .btn:hover { background: var(--border); }
  .btn-primary { background: var(--accent); border-color: var(--accent); color: #0f1115; }
  .btn-primary:hover { background: var(--accent-hover); border-color: var(--accent-hover); }
  .btn:disabled { opacity: 0.6; cursor: not-allowed; }
  .spinner { animation: spin 0.8s linear infinite; width: 14px; height: 14px; }
  @keyframes spin { from { transform: rotate(0deg); } to { transform: rotate(360deg); } }
  .table-wrap { overflow-x: auto; }
  table { width: 100%; border-collapse: collapse; font-size: 0.85rem; }
  thead th { text-align: left; padding: 8px 12px; font-weight: 500; color: var(--muted); font-size: 0.75rem; text-transform: uppercase; letter-spacing: 0.04em; border-bottom: 1px solid var(--border); white-space: nowrap; }
  thead th:first-child { padding-left: 14px; }
  tbody td { padding: 7px 12px; border-bottom: 1px solid var(--border); vertical-align: middle; }
  tbody td:first-child { padding-left: 14px; }
  tbody tr:last-child td { border-bottom: none; }
  tbody tr:hover { background: rgba(255, 255, 255, 0.02); }
  tbody tr.clickable { cursor: pointer; }
  tbody tr.clickable:hover { background: rgba(255, 255, 255, 0.04); }
  tbody tr.clickable .name { color: var(--accent); }
  .name { font-weight: 500; color: var(--text); white-space: nowrap; }
  .branch { font-family: var(--font-mono); font-size: 0.8rem; color: var(--muted); }
  .status { display: inline-flex; align-items: center; gap: 6px; font-size: 0.8rem; font-weight: 500; }
  .dot { width: 7px; height: 7px; border-radius: 50%; flex-shrink: 0; box-shadow: 0 0 5px 1px var(--dot-glow); }
  .platform { text-align: center; }
  .platform svg { width: 14px; height: 14px; }
  .check { color: var(--success); }
  .dash { color: var(--border); }
  .commit { color: var(--muted); font-size: 0.8rem; white-space: nowrap; }
</style>
