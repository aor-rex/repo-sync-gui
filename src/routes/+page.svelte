<svelte:head>
  <title>repo-sync</title>
</svelte:head>

<script>
  import { goto } from '$app/navigation';
</script>

<div class="welcome">
  <div class="logo">
    <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" width="48" height="48">
      <polygon points="12 2 22 8.5 22 15.5 12 22 2 15.5 2 8.5 12 2"/>
      <line x1="12" y1="22" x2="12" y2="15.5"/>
      <polyline points="22 8.5 12 15.5 2 8.5"/>
      <polyline points="2 15.5 12 8.5 22 15.5"/>
      <line x1="12" y1="2" x2="12" y2="8.5"/>
    </svg>
  </div>
  <h1>repo-sync</h1>
  <p class="desc">Manage, view, and sync your Git repositories to Codeberg, GitLab, and GitHub.</p>
  <button class="btn btn-primary btn-lg" on:click={() => goto('/dashboard')}>
    Open Dashboard
    <svg viewBox="0 0 16 16" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" width="16" height="16">
      <polyline points="6 3 11 8 6 13"/>
    </svg>
  </button>
</div>

<style>
  .welcome {
    display: flex;
    flex-direction: column;
    align-items: center;
    justify-content: center;
    min-height: 100vh;
    text-align: center;
    gap: 16px;
    padding: 40px;
  }

  .logo {
    color: var(--accent);
    margin-bottom: 8px;
  }

  h1 {
    font-size: 2rem;
    font-weight: 700;
    color: var(--text);
    letter-spacing: -0.02em;
  }

  .desc {
    font-size: 1rem;
    color: var(--muted);
    max-width: 380px;
    line-height: 1.5;
    margin-bottom: 8px;
  }

  .btn {
    display: inline-flex;
    align-items: center;
    gap: 8px;
    padding: 8px 16px;
    font-size: 0.8rem;
    font-weight: 500;
    border-radius: 4px;
    border: 1px solid var(--border);
    background: var(--surface);
    color: var(--text);
    cursor: pointer;
    transition: background 0.15s, border-color 0.15s;
  }

  .btn:hover { background: var(--border); }

  .btn-primary {
    background: var(--accent);
    border-color: var(--accent);
    color: #0f1115;
  }

  .btn-primary:hover {
    background: var(--accent-hover);
    border-color: var(--accent-hover);
  }

  .btn-lg {
    padding: 12px 28px;
    font-size: 0.95rem;
    font-weight: 600;
  }
</style>
