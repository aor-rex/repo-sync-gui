<script>
  import { onMount } from 'svelte';
  import { activeSection, selectedRepo, selectedFile, ensureRepoScan, repoList, getRepoPath, logLines, commitMessage, settingsSection, historyData, configData, selectedRepoIndex, getRepoIndex } from '$lib/stores/navigation.svelte.js';
  import { getBranches, getFileTree, getCommits, switchBranch, getHistory, configShow, syncRepo, setupRepo } from '$lib/api.js';
  import BranchPicker from './BranchPicker.svelte';
  import FileTree from './FileTree.svelte';
  import FolderIcon from './icons/Folder.svelte';

  let branches = [];
  let fileNodes = [];
  let commits = [];
  let loading = false;
  let slowLoad = false;
  let slowTimer = null;
  let search = '';
  let syncing = false;
  let settingUp = false;
  let syncPrompting = false;
  let repos = [];
  let showAllBranches = false;
  let showPlatformSelect = false;
  let selectedPlatforms = { codeberg: true, gitlab: true, github: false };

  // Resizable panel width
  let panelWidth = 240;
  let isDraggingPanel = false;
  let dragStartX = 0;
  let dragStartWidth = 0;

  // Draggable section heights
  let logHeight = 150;
  let commitHeight = 50;
  let isDraggingLog = false;
  let isDraggingCommit = false;
  let dragStartY = 0;
  let dragStartLogH = 0;
  let dragStartCommitH = 0;

  function onGlobalMouseMove(e) {
    if (isDraggingPanel) {
      panelWidth = Math.max(160, Math.min(500, dragStartWidth + (e.clientX - dragStartX)));
    }
    if (isDraggingLog) {
      // Invert: drag UP (decreasing Y) → log grows
      logHeight = Math.max(60, Math.min(350, dragStartLogH - (e.clientY - dragStartY)));
    }
    if (isDraggingCommit) {
      // Invert: drag UP (decreasing Y) → commit grows
      commitHeight = Math.max(36, Math.min(150, dragStartCommitH - (e.clientY - dragStartY)));
    }
  }

  function onGlobalMouseUp() {
    isDraggingPanel = false;
    isDraggingLog = false;
    isDraggingCommit = false;
    document.body.style.cursor = '';
    document.body.style.userSelect = '';
  }

  function startPanelDrag(e) {
    e.preventDefault();
    e.stopPropagation();
    isDraggingPanel = true;
    dragStartX = e.clientX;
    dragStartWidth = panelWidth;
    document.body.style.cursor = 'col-resize';
    document.body.style.userSelect = 'none';
  }

  function startLogDrag(e) {
    e.preventDefault();
    e.stopPropagation();
    isDraggingLog = true;
    dragStartY = e.clientY;
    dragStartLogH = logHeight;
    document.body.style.cursor = 'row-resize';
    document.body.style.userSelect = 'none';
  }

  function startCommitDrag(e) {
    e.preventDefault();
    e.stopPropagation();
    isDraggingCommit = true;
    dragStartY = e.clientY;
    dragStartCommitH = commitHeight;
    document.body.style.cursor = 'row-resize';
    document.body.style.userSelect = 'none';
  }

  function startSlowTimer() {
    slowLoad = false;
    slowTimer = setTimeout(() => { slowLoad = true; }, 2000);
  }

  function clearSlowTimer() {
    if (slowTimer) { clearTimeout(slowTimer); slowTimer = null; }
    slowLoad = false;
  }

  async function selectRepo(repo) {
    const idx = getRepoIndex(repo.name);
    selectedRepo.set({ name: repo.name, path: getRepoPath(repo.name) });
    selectedFile.set(null);
    if (idx !== null) selectedRepoIndex.set(idx);
    const path = getRepoPath(repo.name);
    if (path) await loadRepoDetail(path);
  }

  async function loadRepoDetail(path) {
    if (!path) return;
    loading = true;
    showAllBranches = false;
    startSlowTimer();
    try {
      const [branchData, treeData, commitsData] = await Promise.all([
        getBranches(path),
        getFileTree(path, null),
        getCommits(path, null, 20),
      ]);
      branches = branchData;
      fileNodes = treeData;
      commits = commitsData;
    } catch (e) {
      console.error('Failed to load repo:', e);
    } finally {
      loading = false;
      clearSlowTimer();
    }
  }

  async function handleBranchChange(branch) {
    const repo = $selectedRepo;
    if (!repo) return;
    await switchBranch(repo.path, branch);
    selectedFile.set(null);
    await loadRepoDetail(repo.path);
  }

  async function handleFileSelect(file) {
    try {
      const repo = $selectedRepo;
      if (!repo) return;
      const content = await getFileContent(repo.path, file.path, null);
      selectedFile.set({ name: file.name, path: file.path, content });
    } catch (e) {
      selectedFile.set({ name: file.name, path: file.path, content: `Error: ${e}` });
    }
  }

  function goBack() {
    selectedRepo.set(null);
    selectedFile.set(null);
  }

  async function handleSync() {
    if (syncing || settingUp) return;
    syncPrompting = true;
    showPlatformSelect = true;
  }

  async function handleSetup() {
    if (settingUp || syncing) return;
    settingUp = true;
    const repo = $selectedRepo;
    const idx = $selectedRepoIndex;
    try {
      logLines.set([...$logLines, { text: `$ repo-sync setup ${idx !== null ? idx : repo.name} -p codeberg,gitlab`, type: 'info' }]);
      const result = await setupRepo(idx, ['codeberg', 'gitlab']);
      if (result.error) {
        logLines.set([...$logLines, { text: `Error: ${result.error}`, type: 'error' }]);
      } else if (result.repos && result.repos.length > 0) {
        const r = result.repos[0];
        if (r.success) {
          for (const [platform, res] of Object.entries(r.platforms || {})) {
            const label = platform === 'codeberg' ? 'Codeberg' : platform === 'gitlab' ? 'GitLab' : 'GitHub';
            if (res.success) {
              logLines.set([...$logLines, { text: `✓ ${label}: ${res.message}`, type: 'ok' }]);
            } else {
              logLines.set([...$logLines, { text: `✗ ${label}: ${res.message}`, type: 'error' }]);
            }
          }
          if (r.remote_config && r.remote_config.success) {
            logLines.set([...$logLines, { text: r.remote_config.message, type: 'ok' }]);
          }
          logLines.set([...$logLines, { text: `Setup complete for ${r.name}`, type: 'ok' }]);
        } else {
          logLines.set([...$logLines, { text: `Error: Setup failed for ${r.name}: ${r.error}`, type: 'error' }]);
        }
      }
    } catch (e) {
      logLines.set([...$logLines, { text: `Error: Failed to setup remotes: ${e}`, type: 'error' }]);
      logLines.set([...$logLines, { text: `  Fix: Check token permissions and retry`, type: 'warn' }]);
    } finally {
      settingUp = false;
    }
  }

  async function handleConfirmSync() {
    if (!syncPrompting) return;
    syncing = true;
    syncPrompting = false;
    const repo = $selectedRepo;
    const msg = $commitMessage;
    const idx = $selectedRepoIndex;
    const platforms = Object.entries(selectedPlatforms).filter(([, v]) => v).map(([k]) => k);
    if (idx === null || idx === undefined) {
      logLines.set([...$logLines, { text: `Error: Repo index unknown. Refresh the dashboard first.`, type: 'error' }]);
      syncing = false;
      return;
    }
    if (platforms.length === 0) {
      logLines.set([...$logLines, { text: `Error: No platforms selected`, type: 'error' }]);
      syncing = false;
      return;
    }
    try {
      logLines.set([...$logLines, { text: `$ repo-sync sync ${idx} -p ${platforms.join(',')} -m "${msg}"`, type: 'info' }]);
      const result = await syncRepo(idx, platforms, msg);
      if (result.error) {
        logLines.set([...$logLines, { text: `Error: ${result.error}`, type: 'error' }]);
      } else if (result.repos && result.repos.length > 0) {
        const r = result.repos[0];
        if (r.success) {
          for (const [platform, res] of Object.entries(r.platforms || {})) {
            const label = platform === 'codeberg' ? 'Codeberg' : platform === 'gitlab' ? 'GitLab' : 'GitHub';
            if (res.success) {
              logLines.set([...$logLines, { text: `✓ ${label}: ${res.message}`, type: 'ok' }]);
            } else {
              logLines.set([...$logLines, { text: `✗ ${label}: ${res.message}`, type: 'error' }]);
            }
          }
          logLines.set([...$logLines, { text: `Sync complete: ${result.success}/${result.total} succeeded`, type: 'ok' }]);
          const hist = await getHistory();
          historyData.set(hist);
        } else {
          // Parse sync failure for helpful messages
          const err = r.error || '';
          // "nothing to commit" is when committed=false and platforms is empty
          if (r.committed === false && (!r.platforms || Object.keys(r.platforms).length === 0)) {
            logLines.set([...$logLines, { text: `${r.name}: Working tree clean — nothing to commit or push`, type: 'warn' }]);
          } else if (err.includes('permission') || err.includes('401') || err.includes('auth')) {
            logLines.set([...$logLines, { text: `✗ ${r.name}: Authentication failed — check your tokens`, type: 'error' }]);
          } else if (err.includes('not a git repo') || err.includes('no-git')) {
            logLines.set([...$logLines, { text: `✗ ${r.name}: Not a git repository`, type: 'error' }]);
          } else if (err.includes('Git command failed')) {
            // Strip the noisy CLI output, show just the relevant part
            const clean = err.split('\n')[0].replace('Git command failed: ', '');
            logLines.set([...$logLines, { text: `✗ ${r.name}: ${clean}`, type: 'error' }]);
            logLines.set([...$logLines, { text: `  Fix: Check git status and resolve conflicts`, type: 'warn' }]);
          } else {
            logLines.set([...$logLines, { text: `✗ ${r.name}: ${err}`, type: 'error' }]);
          }
          // Log per-platform failures
          for (const [platform, res] of Object.entries(r.platforms || {})) {
            if (!res.success) {
              const label = platform === 'codeberg' ? 'Codeberg' : platform === 'gitlab' ? 'GitLab' : 'GitHub';
              logLines.set([...$logLines, { text: `  ✗ ${label}: ${res.message}`, type: 'error' }]);
            }
          }
        }
      }
    } catch (e) {
      const err = String(e);
      logLines.set([...$logLines, { text: `Error: Sync failed for ${repo.name}: ${err}`, type: 'error' }]);
      if (err.includes('auth') || err.includes('401') || err.includes('token')) {
        logLines.set([...$logLines, { text: `  Fix: Run 'repo-sync config set -t TOKEN codeberg' to update your token`, type: 'warn' }]);
      } else if (err.includes('remote') || err.includes('not found')) {
        logLines.set([...$logLines, { text: `  Fix: Run 'repo-sync setup ${idx} -p codeberg' to configure remotes`, type: 'warn' }]);
      } else {
        logLines.set([...$logLines, { text: `  Fix: Check your connection and retry`, type: 'warn' }]);
      }
    } finally {
      syncing = false;
      showPlatformSelect = false;
    }
  }

  async function getFileContent(repoPath, filePath, refspec) {
    return import('$lib/api.js').then(m => m.getFileContent(repoPath, filePath, refspec));
  }

  function formatHistTime(time) {
    if (!time || time === '—') return '';
    try {
      const d = new Date(time);
      const ago = Math.floor((Date.now() - d.getTime()) / 1000);
      if (ago < 60) return 'just now';
      if (ago < 3600) return Math.floor(ago / 60) + 'm ago';
      if (ago < 86400) return Math.floor(ago / 3600) + 'h ago';
      return Math.floor(ago / 86400) + 'd ago';
    } catch {
      return time;
    }
  }

  const platformLabels = { codeberg: 'Codeberg', gitlab: 'GitLab', github: 'GitHub' };

  onMount(async () => {
    window.addEventListener('mousemove', onGlobalMouseMove);
    window.addEventListener('mouseup', onGlobalMouseUp);

    const sub = repoList.subscribe(v => { repos = v; });
    await ensureRepoScan();

    const hist = await getHistory();
    historyData.set(hist);

    const config = await configShow();
    configData.set(config);

    const currentRepo = $selectedRepo;
    if (currentRepo && currentRepo.path) {
      await loadRepoDetail(currentRepo.path);
    }

    return () => {
      window.removeEventListener('mousemove', onGlobalMouseMove);
      window.removeEventListener('mouseup', onGlobalMouseUp);
      sub();
    };
  });
</script>

<aside class="side-panel" style="width: {panelWidth}px; min-width: 160px; max-width: 500px;">
  <div class="resize-handle" class:dragging={isDraggingPanel} on:mousedown={startPanelDrag}></div>

  {#if $selectedRepo}
    <!-- Repo detail -->
    <div class="panel-header">
      <button class="back-btn" on:click={goBack} title="Back to repos">
        <svg viewBox="0 0 16 16" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" width="12" height="12">
          <polyline points="10 2 4 8 10 14"/>
        </svg>
      </button>
      <span class="repo-title">{$selectedRepo.name}</span>
      <div class="repo-actions">
        <button class="action-btn" on:click={handleSync} disabled={syncing} title="Sync this repo">
          {#if syncing}
            <svg class="spinner-sm" viewBox="0 0 16 16" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round">
              <path d="M1.5 8a6.5 6.5 0 1 1 1.76 4.47"/>
            </svg>
          {:else}
            <svg viewBox="0 0 16 16" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round" width="12" height="12">
              <path d="M14 2v4h-4M2 14v-4h4"/><path d="M13.47 6.53a6.5 6.5 0 1 1-1.47-2.03"/>
            </svg>
          {/if}
        </button>
        <button class="action-btn" on:click={handleSetup} disabled={settingUp} title="Setup remotes">
          <svg viewBox="0 0 16 16" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round" width="12" height="12">
            <circle cx="8" cy="8" r="2.5"/><path d="M10.5 5.5a4.5 4.5 0 0 1 0 5M5.5 10.5a4.5 4.5 0 0 1 0-5"/>
          </svg>
        </button>
      </div>
    </div>

    {#if branches.length > 0}
      <div class="branch-row">
        <BranchPicker branches={branches} current={branches[0]} onChange={handleBranchChange} />
        {#if branches.length > 5}
          <button class="view-all-btn" on:click={() => showAllBranches = !showAllBranches} title="View all branches">
            <svg viewBox="0 0 16 16" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round" width="14" height="14">
              <line x1="4" y1="6" x2="12" y2="6"/>
              <line x1="4" y1="10" x2="12" y2="10"/>
              <line x1="4" y1="14" x2="12" y2="14"/>
              <polyline points="2 2 4 2 4 4"/>
            </svg>
          </button>
        {/if}
      </div>
      {#if showAllBranches}
        <div class="all-branches">
          {#each branches as branch}
            <button
              class="branch-item"
              class:active={branch === branches[0]}
              on:click={() => { handleBranchChange(branch); showAllBranches = false; }}
            >
              {branch}
              {#if branch === branches[0]}<span class="branch-active">✓</span>{/if}
            </button>
          {/each}
        </div>
      {/if}
    {/if}

    {#if loading}
      <div class="panel-content">
        {#if slowLoad}
          <p class="loading-slow">Loading large repo…</p>
        {:else}
          <p class="loading">Scanning…</p>
        {/if}
      </div>
    {:else}
      <div class="panel-content repo-detail">
        <FileTree nodes={fileNodes} onFileSelect={handleFileSelect} />
      </div>
      <div class="splitter" on:mousedown={startLogDrag}><div class="splitter-grip"></div></div>
      <div class="log-section" style="height: {logHeight}px;">
        <div class="log-header"><span>Log</span></div>
        <div class="log-body">
          {#each $logLines as line}
            <div class="log-line" class:ok={line.type==='ok'} class:fail={line.type==='fail'} class:warn={line.type==='warn'} class:error={line.type==='error'}>
              <span class="log-prefix">{line.type === 'ok' ? '✓' : line.type === 'fail' ? '✗' : line.type === 'warn' ? '!' : line.type === 'error' ? '✗' : '>'}</span>
              {line.text}
            </div>
          {/each}
          {#if $logLines.length === 0}
            <div class="log-empty">No activity yet</div>
          {/if}
        </div>
      </div>
      <div class="splitter" on:mousedown={startCommitDrag}><div class="splitter-grip"></div></div>
      <div class="commit-section" style="height: {commitHeight}px;">
        {#if showPlatformSelect}
          <div class="platform-select">
            <span class="platform-label">Platforms:</span>
            <label class="platform-check">
              <input type="checkbox" bind:checked={selectedPlatforms.codeberg} /> Codeberg
            </label>
            <label class="platform-check">
              <input type="checkbox" bind:checked={selectedPlatforms.gitlab} /> GitLab
            </label>
            <label class="platform-check">
              <input type="checkbox" bind:checked={selectedPlatforms.github} /> GitHub
            </label>
          </div>
        {/if}
        <div class="commit-row">
          <input
            class="commit-input"
            type="text"
            placeholder="Commit message…"
            bind:value={$commitMessage}
            disabled={!syncPrompting}
          />
          <button
            class="commit-confirm"
            class:active={syncPrompting}
            on:click={handleConfirmSync}
            disabled={!syncPrompting || syncing}
            title="Confirm sync"
          >
            {#if syncing}
              <svg class="spinner-sm" viewBox="0 0 16 16" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round">
                <path d="M1.5 8a6.5 6.5 0 1 1 1.76 4.47"/>
              </svg>
            {:else}
              <svg viewBox="0 0 16 16" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" width="14" height="14">
                <polyline points="3 8 7 12 13 4"/>
              </svg>
            {/if}
          </button>
        </div>
      </div>
    {/if}

  {:else if $activeSection === 'repos'}
    <div class="panel-header">Repositories</div>
    {#if repos.length > 0}
      <div class="panel-search">
        <input type="text" placeholder="Filter repos…" bind:value={search} />
      </div>
    {/if}
    <div class="panel-content">
      {#each repos as repo}
        {#if repo.name.toLowerCase().includes((search || '').toLowerCase())}
          <button class="repo-item" on:click={() => selectRepo(repo)}>
            <span class="icon"><FolderIcon /></span>
            <span class="label">{repo.name}</span>
            {#if repo.dirty}
              <span class="badge dirty">●</span>
            {/if}
          </button>
        {/if}
      {/each}
    </div>

  {:else if $activeSection === 'history'}
    <div class="panel-header">History</div>
    <div class="panel-content">
      {#if Object.keys($historyData).length > 0}
        {#each Object.entries($historyData) as [repoName, platforms]}
          <div class="hist-repo">{repoName}</div>
          {#each Object.entries(platforms) as [platform, entry]}
            <div class="hist-entry" class:ok={entry.success} class:fail={!entry.success}>
              <span class="hist-platform">{platformLabels[platform] || platform}</span>
              <span class="hist-status">{#if entry.success}✓{:else}✗{/if}</span>
              <span class="hist-time">{formatHistTime(entry.time)}</span>
            </div>
          {/each}
        {/each}
      {:else}
        <p class="empty">No sync history yet</p>
      {/if}
    </div>

  {:else if $activeSection === 'settings'}
    <div class="panel-header">Settings</div>
    <div class="panel-content">
      <button class="settings-item" class:active={$settingsSection==='tokens'} on:click={() => settingsSection.set('tokens')}>
        <svg class="set-icon" viewBox="0 0 16 16" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round" width="14" height="14">
          <rect x="3" y="7" width="10" height="6" rx="1"/><path d="M5 7V4a2 2 0 0 1 4 0v3"/>
        </svg>
        <span class="set-label">Tokens</span>
      </button>
      <button class="settings-item" class:active={$settingsSection==='baseDir'} on:click={() => settingsSection.set('baseDir')}>
        <svg class="set-icon" viewBox="0 0 16 16" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round" width="14" height="14">
          <path d="M14 13a1 1 0 0 1-1 1H3a1 1 0 0 1-1-1V3a1 1 0 0 1 1-1h4l2 2h5a1 1 0 0 1 1 1z"/>
        </svg>
        <span class="set-label">Base Directory</span>
      </button>
      <button class="settings-item" class:active={$settingsSection==='defaults'} on:click={() => settingsSection.set('defaults')}>
        <svg class="set-icon" viewBox="0 0 16 16" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round" width="14" height="14">
          <polygon points="8 1 10.5 6 16 7 12 10.5 13 16 8 13 3 16 4 10.5 0 7 5.5 6"/>
        </svg>
        <span class="set-label">Defaults</span>
      </button>
      <button class="settings-item" class:active={$settingsSection==='preflight'} on:click={() => settingsSection.set('preflight')}>
        <svg class="set-icon" viewBox="0 0 16 16" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round" width="14" height="14">
          <circle cx="8" cy="8" r="6"/><path d="M8 5v3l2 2"/>
        </svg>
        <span class="set-label">Pre-flight</span>
      </button>
    </div>

  {:else}
    <div class="panel-header">Repositories</div>
    <div class="panel-content">
      {#each repos.slice(0, 15) as repo}
        <button class="repo-item" on:click={() => selectRepo(repo)}>
          <span class="icon"><FolderIcon /></span>
          <span class="label">{repo.name}</span>
        </button>
      {/each}
    </div>
  {/if}
</aside>

<style>
  .side-panel { background: var(--side-panel); border-right: 1px solid var(--border); display: flex; flex-direction: column; overflow: hidden; height: 100vh; position: relative; }
  .resize-handle { position: absolute; right: -3px; top: 0; bottom: 0; width: 6px; cursor: col-resize; z-index: 10; }
  .resize-handle:hover, .resize-handle.dragging { background: var(--accent); opacity: 0.3; }
  .panel-header { display: flex; align-items: center; gap: 6px; padding: 10px 14px; font-size: 0.75rem; font-weight: 600; text-transform: uppercase; letter-spacing: 0.06em; color: var(--muted); border-bottom: 1px solid var(--border); }
  .repo-title { color: var(--text); font-weight: 600; text-transform: none; letter-spacing: 0; font-size: 0.85rem; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  .repo-actions { display: flex; gap: 4px; margin-left: auto; flex-shrink: 0; }
  .action-btn { display: flex; align-items: center; justify-content: center; width: 24px; height: 24px; padding: 0; color: var(--muted); background: none; border: none; cursor: pointer; border-radius: 4px; transition: color 0.15s, background 0.15s; }
  .action-btn:hover { color: var(--text); background: rgba(255, 255, 255, 0.05); }
  .action-btn:disabled { opacity: 0.4; cursor: not-allowed; }
  .spinner-sm { animation: spin 0.8s linear infinite; width: 12px; height: 12px; }
  @keyframes spin { from { transform: rotate(0deg); } to { transform: rotate(360deg); } }
  .back-btn { display: flex; align-items: center; justify-content: center; width: 20px; height: 20px; padding: 0; color: var(--muted); background: none; border: none; cursor: pointer; transition: color 0.15s; flex-shrink: 0; }
  .back-btn:hover { color: var(--text); }
  .branch-row { padding: 8px 10px; border-bottom: 1px solid var(--border); display: flex; align-items: center; gap: 6px; }
  .view-all-btn { display: flex; align-items: center; justify-content: center; width: 24px; height: 24px; padding: 0; color: var(--muted); background: none; border: 1px solid var(--border); border-radius: 4px; cursor: pointer; transition: color 0.15s, background 0.15s; flex-shrink: 0; }
  .view-all-btn:hover { color: var(--text); background: rgba(255, 255, 255, 0.05); }
  .all-branches { max-height: 160px; overflow-y: auto; padding: 4px 0; border-bottom: 1px solid var(--border); }
  .branch-item { display: flex; align-items: center; justify-content: space-between; width: 100%; padding: 4px 14px; font-size: 0.78rem; font-family: var(--font-mono); color: var(--text); background: none; border: none; cursor: pointer; text-align: left; transition: background 0.1s; }
  .branch-item:hover { background: rgba(255, 255, 255, 0.03); }
  .branch-item.active { color: var(--accent); }
  .branch-active { color: var(--accent); font-size: 0.7rem; }
  .panel-search { padding: 8px 10px; border-bottom: 1px solid var(--border); }
  .panel-search input { width: 100%; padding: 5px 8px; font-size: 0.8rem; background: var(--surface); border: 1px solid var(--border); border-radius: 4px; outline: none; transition: border-color 0.15s; color: var(--text); }
  .panel-search input:focus { border-color: var(--accent); }
  .panel-search input::placeholder { color: var(--muted); }
  .panel-content { flex: 1; overflow-y: auto; overflow-x: hidden; padding: 4px 0; }
  .panel-content.repo-detail { flex: 1; min-height: 0; overflow-y: auto; }
  .splitter { height: 8px; cursor: row-resize; display: flex; align-items: center; justify-content: center; background: var(--bg); flex-shrink: 0; }
  .splitter:hover .splitter-grip, .splitter.dragging .splitter-grip { background: var(--accent); }
  .splitter-grip { width: 40px; height: 3px; background: var(--border); border-radius: 2px; transition: background 0.15s; }
  .log-section { overflow: hidden; flex-shrink: 0; min-height: 0; }
  .log-header { display: flex; align-items: center; justify-content: space-between; padding: 4px 14px; font-size: 0.7rem; font-weight: 600; text-transform: uppercase; letter-spacing: 0.05em; color: var(--muted); }
  .log-body { overflow-y: auto; overflow-x: hidden; padding: 2px 14px; font-family: var(--font-mono); font-size: 0.75rem; max-height: 100%; }
  .log-line { padding: 2px 0; color: var(--muted); display: flex; gap: 5px; }
  .log-line.ok { color: var(--success); }
  .log-line.fail { color: var(--error); }
  .log-line.warn { color: var(--warning); }
  .log-line.error { color: var(--error); font-weight: 600; }
  .log-prefix { color: var(--muted); flex-shrink: 0; font-weight: 700; }
  .log-empty { padding: 8px 0; color: var(--muted); font-size: 0.75rem; text-align: center; }
  .loading, .loading-slow { padding: 16px 14px; color: var(--muted); font-size: 0.82rem; }
  .loading-slow { color: var(--warning); }
  .repo-item { display: flex; align-items: center; gap: 8px; width: 100%; padding: 5px 14px; font-size: 0.85rem; color: var(--text); background: none; border: none; cursor: pointer; transition: background 0.1s; text-align: left; }
  .repo-item:hover { background: rgba(255, 255, 255, 0.03); }
  .repo-item .icon { color: var(--muted); display: flex; align-items: center; width: 16px; height: 16px; flex-shrink: 0; }
  .repo-item .label { flex: 1; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  .repo-item .badge { font-size: 0.7rem; padding: 1px 6px; border-radius: 8px; background: rgba(250, 204, 21, 0.2); color: var(--warning); }
  .empty { padding: 16px 14px; color: var(--muted); font-size: 0.82rem; text-align: center; }
  .hist-repo { padding: 6px 14px 3px; font-weight: 600; color: var(--text); font-size: 0.82rem; border-bottom: 1px solid var(--border); }
  .hist-entry { display: flex; align-items: center; gap: 6px; padding: 3px 14px; font-family: var(--font-mono); font-size: 0.72rem; color: var(--muted); border-bottom: 1px solid var(--border); }
  .hist-entry:last-child { border-bottom: none; }
  .hist-entry.ok { color: var(--success); }
  .hist-entry.fail { color: var(--error); }
  .hist-platform { width: 70px; font-weight: 700; flex-shrink: 0; }
  .hist-status { width: 14px; font-weight: 700; flex-shrink: 0; }
  .hist-time { flex: 1; color: var(--muted); }
  .settings-item { display: flex; align-items: center; gap: 8px; width: 100%; padding: 5px 14px; font-size: 0.85rem; color: var(--text); background: none; border: none; cursor: pointer; text-align: left; transition: background 0.1s; }
  .settings-item:hover { background: rgba(255, 255, 255, 0.03); }
  .settings-item.active { color: var(--accent); background: var(--accent-bg); }
  .set-icon { width: 14px; height: 14px; flex-shrink: 0; }
  .set-label { color: var(--text); }
  .commit-section { border-top: 1px solid var(--border); padding: 6px 14px; flex-shrink: 0; }
  .platform-select { display: flex; align-items: center; gap: 8px; padding: 4px 0 6px; flex-wrap: wrap; }
  .platform-label { font-size: 0.72rem; color: var(--muted); font-weight: 600; }
  .platform-check { display: inline-flex; align-items: center; gap: 4px; font-size: 0.75rem; color: var(--text); cursor: pointer; }
  .platform-check input { accent-color: var(--accent); }
  .commit-row { display: flex; gap: 6px; align-items: center; }
  .commit-input { flex: 1; padding: 5px 8px; font-size: 0.78rem; font-family: var(--font-mono); background: var(--surface); border: 1px solid var(--border); border-radius: 4px; outline: none; color: var(--text); }
  .commit-input:focus { border-color: var(--accent); }
  .commit-input::placeholder { color: var(--muted); }
  .commit-input:disabled { opacity: 0.5; cursor: not-allowed; }
  .commit-confirm { display: flex; align-items: center; justify-content: center; width: 30px; height: 30px; padding: 0; border: 1px solid var(--border); border-radius: 4px; background: var(--surface); color: var(--muted); cursor: pointer; transition: all 0.15s; flex-shrink: 0; }
  .commit-confirm:disabled { opacity: 0.4; cursor: not-allowed; }
  .commit-confirm.active { border-color: var(--accent); color: var(--accent); background: var(--accent-bg); }
  .commit-confirm:not(:disabled):hover { background: var(--border); }
  .commit-confirm.active:not(:disabled):hover { background: rgba(224, 85, 85, 0.15); }
</style>
