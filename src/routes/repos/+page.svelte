<svelte:head>
  <title>Repositories — repo-sync</title>
</svelte:head>

<script>
  import { selectedRepo, selectedFile, commitMessage } from '$lib/stores/navigation.svelte.js';
  import { getCommits } from '$lib/api.js';
  import CodeViewer from '$lib/components/CodeViewer.svelte';
  import CommitList from '$lib/components/CommitList.svelte';

  $: repo = $selectedRepo;
  $: file = $selectedFile;
  $: msg = $commitMessage;

  let commits = [];
  let loadingCommits = false;

  async function loadCommits() {
    if (!repo || loadingCommits) return;
    loadingCommits = true;
    try {
      commits = await getCommits(repo.path, null, 20);
    } catch (e) {
      commits = [];
    } finally {
      loadingCommits = false;
    }
  }

  // Reload commits when repo changes
  $: if (repo) loadCommits();
</script>

{#if repo}
  <div class="page">
    {#if file}
      <div class="code-section">
        <CodeViewer fileName={file.name} content={file.content} />
      </div>
      <div class="commit-msg-section">
        <span class="commit-label">Commit message</span>
        <code class="commit-display">{msg}</code>
      </div>
    {:else}
      <div class="empty-state">
        <svg viewBox="0 0 16 16" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round" width="32" height="32">
          <path d="M14 13a1 1 0 0 1-1 1H3a1 1 0 0 1-1-1V3a1 1 0 0 1 1-1h4l2 2h5a1 1 0 0 1 1 1z"/>
        </svg>
        <p>Select a file from the sidebar to view its contents.</p>
      </div>
    {/if}

    {#if commits.length > 0}
      <CommitList commits={commits} platformUrl={`https://codeberg.org/aor_rex/${repo.name}/commit/{hash}`} />
    {/if}
  </div>
{:else}
  <div class="empty-state large">
    <svg viewBox="0 0 16 16" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round" width="40" height="40">
      <path d="M14 13a1 1 0 0 1-1 1H3a1 1 0 0 1-1-1V3a1 1 0 0 1 1-1h4l2 2h5a1 1 0 0 1 1 1z"/>
    </svg>
    <p>Select a repository from the sidebar to view files, commits, and code.</p>
  </div>
{/if}

<style>
  .page {
    display: flex;
    flex-direction: column;
    gap: 20px;
  }

  .code-section { margin-bottom: 4px; }
  .commit-msg-section {
    border: 1px solid var(--border);
    border-radius: 6px;
    padding: 10px 14px;
    background: var(--surface);
  }
  .commit-label {
    display: block;
    font-size: 0.7rem;
    font-weight: 600;
    text-transform: uppercase;
    letter-spacing: 0.05em;
    color: var(--muted);
    margin-bottom: 4px;
  }
  .commit-display {
    font-family: var(--font-mono);
    font-size: 0.82rem;
    color: var(--text);
    background: var(--bg);
    padding: 4px 8px;
    border-radius: 3px;
    display: block;
  }

  .empty-state {
    display: flex;
    flex-direction: column;
    align-items: center;
    justify-content: center;
    min-height: 50vh;
    color: var(--muted);
    text-align: center;
    gap: 12px;
  }

  .empty-state.large {
    min-height: 70vh;
  }

  .empty-state svg {
    color: var(--border);
  }

  .empty-state p {
    font-size: 0.9rem;
    max-width: 280px;
  }
</style>
