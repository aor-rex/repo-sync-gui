<svelte:head>
  <title>History — repo-sync</title>
</svelte:head>

<script>
  import { historyData } from '$lib/stores/navigation.svelte.js';

  let search = '';

  $: filteredEntries = Object.entries($historyData).filter(([name]) =>
    name.toLowerCase().includes(search.toLowerCase())
  );

  const platformLabels = { codeberg: 'Codeberg', gitlab: 'GitLab', github: 'GitHub' };

  function formatDate(time) {
    if (!time || time === '—') return '—';
    try {
      const d = new Date(time);
      return d.toLocaleDateString() + ' ' + d.toLocaleTimeString([], { hour: '2-digit', minute: '2-digit' });
    } catch {
      return time;
    }
  }
</script>

<div class="main-header">
  <h1>History</h1>
  <p>Timeline of all sync operations</p>
</div>

{#if Object.keys($historyData).length === 0}
  <div class="empty-box">
    <p>No sync history yet. Sync a repo to see it here.</p>
  </div>
{:else}
  <div class="toolbar">
    <input
      type="text"
      class="input search"
      placeholder="Filter by repo…"
      bind:value={search}
      autocomplete="off"
      spellcheck="false"
    />
  </div>

  {#each filteredEntries as [repoName, platforms]}
    <div class="repo-history">
      <div class="repo-history-header">
        <svg class="folder-icon" viewBox="0 0 16 16" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round" width="16" height="16">
          <path d="M14 13a1 1 0 0 1-1 1H3a1 1 0 0 1-1-1V3a1 1 0 0 1 1-1h4l2 2h5a1 1 0 0 1 1 1z"/>
        </svg>
        <span class="repo-history-name">{repoName}</span>
      </div>
      {#each Object.entries(platforms) as [platform, entry]}
        <div class="history-entry">
          <span class="history-platform">
            {platformLabels[platform] || platform}
          </span>
          <span class="history-status" class:ok={entry.success} class:fail={!entry.success}>
            {#if entry.success}✓ Synced{:else}✗ Failed{/if}
          </span>
          <span class="history-time">{formatDate(entry.time)}</span>
          <span class="history-commit">
            {#if entry.commit}"{entry.commit}"{:else}—{/if}
          </span>
        </div>
      {/each}
    </div>
  {/each}

  {#if filteredEntries.length === 0}
    <div class="empty-box">
      <p>No repos match "{search}"</p>
    </div>
  {/if}
{/if}

<style>
  .main-header { margin-bottom: 20px; }
  .main-header h1 { font-size: 1.4rem; font-weight: 600; color: var(--text); }
  .main-header p { color: var(--muted); font-size: 0.85rem; margin-top: 2px; }
  .empty-box { background: var(--surface); border: 1px solid var(--border); border-radius: 6px; padding: 14px 18px; color: var(--muted); font-size: 0.85rem; }
  .toolbar { margin-bottom: 12px; }
  .toolbar .search { width: 240px; }
  .repo-history { border: 1px solid var(--border); border-radius: 6px; margin-bottom: 12px; overflow: hidden; }
  .repo-history-header { display: flex; align-items: center; gap: 8px; padding: 8px 14px; background: var(--surface); border-bottom: 1px solid var(--border); }
  .folder-icon { color: var(--muted); flex-shrink: 0; }
  .repo-history-name { font-weight: 500; color: var(--text); font-size: 0.9rem; }
  .history-entry { display: flex; align-items: center; gap: 10px; padding: 6px 14px; font-size: 0.82rem; border-bottom: 1px solid var(--border); }
  .history-entry:last-child { border-bottom: none; }
  .history-entry:hover { background: rgba(255, 255, 255, 0.02); }
  .history-platform { width: 80px; flex-shrink: 0; color: var(--text); font-weight: 500; }
  .history-status { width: 90px; flex-shrink: 0; font-size: 0.78rem; font-weight: 500; }
  .history-status.ok { color: var(--success); }
  .history-status.fail { color: var(--error); }
  .history-time { width: 160px; flex-shrink: 0; color: var(--muted); font-family: var(--font-mono); font-size: 0.78rem; }
  .history-commit { flex: 1; color: var(--muted); font-family: var(--font-mono); font-size: 0.78rem; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
</style>
