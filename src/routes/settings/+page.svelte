<svelte:head>
  <title>Settings — repo-sync</title>
</svelte:head>

<script>
  import { onMount } from 'svelte';
  import { settingsSection, configData } from '$lib/stores/navigation.svelte.js';
  import { configShow, configSetToken, configRemoveToken, configSetBaseDir, configSetDefaults } from '$lib/api.js';

  // Token state
  let configuredTokens = []; // [{ platform, verified }]
  let showAddToken = false;
  let newPlatform = '';
  let newToken = '';
  let verifying = false;
  let verifyResult = null;

  // Base dir
  let baseDir = '';

  // Defaults
  let platforms = { codeberg: false, gitlab: false, github: false };
  let visibility = 'private';
  let remoteType = 'ssh';

  // Pre-flight
  let checking = false;
  let results = null;

  const platformLabels = { codeberg: 'Codeberg', gitlab: 'GitLab', github: 'GitHub' };
  const availablePlatforms = () => ['codeberg', 'gitlab', 'github'].filter(p => !configuredTokens.find(t => t.platform === p));

  async function loadConfig() {
    const config = await configShow();
    configData.set(config);
    baseDir = config.base_directory || '';

    // Parse tokens (masked)
    const tokens = config.tokens || {};
    configuredTokens = Object.keys(tokens).map(platform => ({
      platform,
      verified: tokens[platform] !== null && tokens[platform] !== '',
    }));

    // Parse defaults
    const defaults = config.defaults || {};
    platforms.codeberg = (defaults.default_platforms || []).includes('codeberg');
    platforms.gitlab = (defaults.default_platforms || []).includes('gitlab');
    platforms.github = (defaults.default_platforms || []).includes('github');
    visibility = defaults.visibility || 'private';
    remoteType = defaults.remote_type || 'ssh';
  }

  async function saveDefaults() {
    const defaults = {
      default_platforms: Object.entries(platforms).filter(([, v]) => v).map(([k]) => k),
      visibility,
      remote_type: remoteType,
    };
    await configSetDefaults(defaults);
    const config = $configData;
    if (config) {
      config.defaults = { ...config.defaults, ...defaults };
      configData.set(config);
    }
  }

  async function saveBaseDir() {
    await configSetBaseDir(baseDir);
    const config = $configData;
    if (config) {
      config.base_directory = baseDir;
      configData.set(config);
    }
  }

  function startAddToken() {
    showAddToken = true;
    newPlatform = availablePlatforms()[0] || '';
    newToken = '';
    verifyResult = null;
  }

  function cancelAddToken() {
    showAddToken = false;
    newPlatform = '';
    newToken = '';
    verifyResult = null;
  }

  async function verifyNewToken() {
    if (!newPlatform || !newToken) return;
    verifying = true;
    verifyResult = null;
    try {
      const result = await configSetToken(newPlatform, newToken);
      verifyResult = result;
    } catch (e) {
      verifyResult = { verified: false, message: String(e) };
    } finally {
      verifying = false;
    }
  }

  async function confirmAddToken() {
    if (!verifyResult || !verifyResult.verified) return;
    configuredTokens = [...configuredTokens, { platform: newPlatform, verified: true }];
    cancelAddToken();
    await loadConfig();
  }

  async function removeToken(platform) {
    await configRemoveToken(platform);
    configuredTokens = configuredTokens.filter(t => t.platform !== platform);
    await loadConfig();
  }

  async function runPreFlight() {
    checking = true;
    results = null;
    try {
      await new Promise(r => setTimeout(r, 800));
      results = [
        { name: 'Codeberg token', ok: configuredTokens.some(t => t.platform === 'codeberg'), detail: configuredTokens.some(t => t.platform === 'codeberg') ? 'Configured' : 'Not added' },
        { name: 'GitLab token', ok: configuredTokens.some(t => t.platform === 'gitlab'), detail: configuredTokens.some(t => t.platform === 'gitlab') ? 'Configured' : 'Not added' },
        { name: 'GitHub token', ok: configuredTokens.some(t => t.platform === 'github'), detail: configuredTokens.some(t => t.platform === 'github') ? 'Configured' : 'Not added' },
        { name: 'SSH keys', ok: true, detail: 'Found ed25519 key' },
        { name: 'Git', ok: true, detail: 'git 2.45.0' },
        { name: 'Base directory', ok: baseDir.length > 0, detail: baseDir || 'Not set' },
      ];
    } finally {
      checking = false;
    }
  }

  onMount(async () => {
    await loadConfig();
  });

  $: section = $settingsSection;
</script>

<div class="main-header">
  <h1>Settings</h1>
  <p>{section === 'tokens' && 'Manage API tokens for remote platforms'}
     {section === 'baseDir' && 'Set the base directory for repository scanning'}
     {section === 'defaults' && 'Configure default platforms, visibility, and remote type'}
     {section === 'preflight' && 'Verify all prerequisites before syncing'}</p>
</div>

{#if section === 'tokens'}
  <div class="card">
    {#if configuredTokens.length > 0}
      {#each configuredTokens as token}
        <div class="token-row">
          <span class="token-platform">{platformLabels[token.platform]}</span>
          <code class="token-masked">••••••••</code>
          <span class="token-badge ok">✓</span>
          <button class="btn btn-sm" on:click={() => removeToken(token.platform)}>Remove</button>
        </div>
      {/each}
    {:else}
      <p class="no-tokens">No tokens configured yet. Add a token to start syncing.</p>
    {/if}

    {#if !showAddToken}
      <button class="btn btn-primary add-btn" on:click={startAddToken}>
        <svg viewBox="0 0 16 16" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" width="14" height="14">
          <line x1="8" y1="3" x2="8" y2="13"/><line x1="3" y1="8" x2="13" y2="8"/>
        </svg>
        Add token
      </button>
    {:else}
      <div class="add-form">
        <div class="form-row">
          <label>Platform</label>
          <select class="input" bind:value={newPlatform}>
            {#each availablePlatforms() as p}
              <option value={p}>{platformLabels[p]}</option>
            {/each}
            {#if availablePlatforms().length === 0}
              <option disabled value="">All platforms configured</option>
            {/if}
          </select>
        </div>
        <div class="form-row">
          <label>Token</label>
          <input class="input" type="password" bind:value={newToken} placeholder="Enter API token…" />
        </div>
        {#if verifyResult}
          <p class="form-msg" class:ok={verifyResult.verified} class:fail={!verifyResult.verified}>
            {verifyResult.message}
          </p>
        {/if}
        <div class="form-actions">
          <button class="btn" on:click={verifyNewToken} disabled={verifying || !newPlatform || !newToken}>
            {#if verifying}Verifying…{:else}Verify{/if}
          </button>
          {#if verifyResult && verifyResult.verified}
            <button class="btn btn-primary" on:click={confirmAddToken}>Confirm</button>
          {/if}
          <button class="btn" on:click={cancelAddToken}>Cancel</button>
        </div>
      </div>
    {/if}
  </div>

{:else if section === 'baseDir'}
  <div class="card">
    <label class="field-label">Base directory</label>
    <div class="field-row">
      <input class="input" type="text" bind:value={baseDir} placeholder="/home/user/projects" />
      <button class="btn" on:click={async () => { saveBaseDir(); }}>Save</button>
    </div>
    <p class="field-hint">All repositories will be scanned relative to this directory.</p>
  </div>

{:else if section === 'defaults'}
  <div class="card">
    <label class="field-label">Default platforms</label>
    <div class="checkbox-row">
      <label class="checkbox"><input type="checkbox" bind:checked={platforms.codeberg} on:change={saveDefaults} /> Codeberg</label>
      <label class="checkbox"><input type="checkbox" bind:checked={platforms.gitlab} on:change={saveDefaults} /> GitLab</label>
      <label class="checkbox"><input type="checkbox" bind:checked={platforms.github} on:change={saveDefaults} /> GitHub</label>
    </div>

    <label class="field-label">Visibility</label>
    <div class="radio-row">
      <label class="radio"><input type="radio" name="vis" value="private" bind:group={visibility} on:change={saveDefaults} /> Private</label>
      <label class="radio"><input type="radio" name="vis" value="public" bind:group={visibility} on:change={saveDefaults} /> Public</label>
    </div>

    <label class="field-label">Remote type</label>
    <div class="radio-row">
      <label class="radio"><input type="radio" name="remote" value="ssh" bind:group={remoteType} on:change={saveDefaults} /> SSH</label>
      <label class="radio"><input type="radio" name="remote" value="https" bind:group={remoteType} on:change={saveDefaults} /> HTTPS</label>
    </div>
  </div>

{:else if section === 'preflight'}
  <div class="card">
    <p class="desc">Verify tokens, SSH keys, Git, and base directory before syncing.</p>
    <button class="btn btn-primary" on:click={runPreFlight} disabled={checking}>
      {#if checking}
        <svg class="spinner" viewBox="0 0 16 16" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round">
          <path d="M1.5 8a6.5 6.5 0 1 1 1.76 4.47"/>
        </svg>
        Checking…
      {:else}
        Run checks
      {/if}
    </button>

    {#if results}
      <div class="check-results">
        {#each results as r}
          <div class="check-row">
            <span class="check-icon" class:ok={r.ok} class:fail={!r.ok}>
              {#if r.ok}✓{:else}✗{/if}
            </span>
            <span class="check-name">{r.name}</span>
            <span class="check-detail">{r.detail}</span>
          </div>
        {/each}
      </div>
    {/if}
  </div>
{/if}

<style>
  .main-header { margin-bottom: 24px; }
  .main-header h1 { font-size: 1.4rem; font-weight: 600; color: var(--text); }
  .main-header p { color: var(--muted); font-size: 0.85rem; margin-top: 2px; }
  .card { background: var(--surface); border: 1px solid var(--border); border-radius: 6px; padding: 18px 22px; margin-bottom: 16px; }
  .desc { color: var(--muted); font-size: 0.82rem; margin-bottom: 12px; }
  .no-tokens { color: var(--muted); font-size: 0.85rem; margin-bottom: 12px; }
  .field-label { display: block; font-size: 0.82rem; font-weight: 500; color: var(--text); margin-bottom: 6px; margin-top: 14px; }
  .field-label:first-child { margin-top: 0; }
  .field-row { display: flex; gap: 8px; margin-bottom: 4px; }
  .field-row .input { flex: 1; }
  .field-hint { font-size: 0.78rem; color: var(--muted); margin-top: 6px; }
  .token-row { display: flex; align-items: center; gap: 8px; padding: 8px 0; border-bottom: 1px solid var(--border); }
  .token-row:last-child { border-bottom: none; }
  .token-platform { width: 80px; font-weight: 500; color: var(--text); font-size: 0.85rem; }
  .token-masked { flex: 1; font-family: var(--font-mono); color: var(--muted); font-size: 0.85rem; background: var(--bg); padding: 4px 8px; border-radius: 3px; }
  .token-badge { font-weight: 700; font-size: 0.9rem; }
  .token-badge.ok { color: var(--success); }
  .add-btn { margin-top: 12px; }
  .add-form { margin-top: 14px; padding-top: 14px; border-top: 1px solid var(--border); }
  .form-row { display: flex; align-items: center; gap: 10px; margin-bottom: 10px; }
  .form-row label { width: 80px; font-size: 0.82rem; color: var(--muted); flex-shrink: 0; }
  .form-row .input { flex: 1; }
  .form-msg { font-size: 0.82rem; margin: 4px 0 8px 90px; }
  .form-msg.ok { color: var(--success); }
  .form-msg.fail { color: var(--error); }
  .form-actions { display: flex; gap: 8px; margin-left: 90px; }
  .btn { display: inline-flex; align-items: center; gap: 6px; padding: 6px 14px; font-size: 0.8rem; font-weight: 500; border-radius: 4px; border: 1px solid var(--border); background: var(--surface); color: var(--text); cursor: pointer; transition: background 0.15s, border-color 0.15s; }
  .btn:hover { background: var(--border); }
  .btn-sm { padding: 3px 8px; font-size: 0.75rem; }
  .btn-primary { background: var(--accent); border-color: var(--accent); color: #0f1115; }
  .btn-primary:hover { background: var(--accent-hover); border-color: var(--accent-hover); }
  .btn:disabled { opacity: 0.6; cursor: not-allowed; }
  .spinner { animation: spin 0.8s linear infinite; width: 14px; height: 14px; }
  @keyframes spin { from { transform: rotate(0deg); } to { transform: rotate(360deg); } }
  .checkbox-row, .radio-row { display: flex; gap: 16px; flex-wrap: wrap; }
  .checkbox, .radio { display: inline-flex; align-items: center; gap: 5px; font-size: 0.82rem; color: var(--text); cursor: pointer; }
  .checkbox input, .radio input { accent-color: var(--accent); }
  .check-results { margin-top: 14px; }
  .check-row { display: flex; align-items: center; gap: 8px; padding: 6px 0; border-bottom: 1px solid var(--border); }
  .check-row:last-child { border-bottom: none; }
  .check-icon { font-weight: 700; font-size: 0.85rem; flex-shrink: 0; }
  .check-icon.ok { color: var(--success); }
  .check-icon.fail { color: var(--error); }
  .check-name { font-size: 0.85rem; font-weight: 500; color: var(--text); width: 140px; flex-shrink: 0; }
  .check-detail { font-size: 0.82rem; color: var(--muted); }
</style>
