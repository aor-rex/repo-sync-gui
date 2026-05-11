<script>
  export let commits = [];
  export let platformUrl = null; // e.g. "https://codeberg.org/user/repo/commit/{hash}"

  let expandedHash = null;

  function toggle(hash) {
    expandedHash = expandedHash === hash ? null : hash;
  }

  function copyHash(hash, e) {
    e.stopPropagation();
    navigator.clipboard?.writeText(hash);
  }

  function viewOnPlatform(hash, e) {
    e.stopPropagation();
    if (platformUrl) {
      const url = platformUrl.replace('{hash}', hash);
      if (typeof window !== 'undefined') {
        window.open(url, '_blank');
      }
    }
  }
</script>

<div class="commits">
  {#if commits.length === 0}
    <div class="empty">No commits to show</div>
  {:else}
    <div class="header">Commits</div>
    <ul>
      {#each commits as commit}
        <li>
          <div class="commit-row" on:click={() => toggle(commit.hash)}>
            <span class="hash" on:click={(e) => copyHash(commit.hash, e)} title="Click to copy">
              {commit.hash}
            </span>
            <span class="message">{commit.message}</span>
            <span class="author">{commit.author}</span>
            <span class="time">{commit.time}</span>
            {#if platformUrl}
              <button class="platform-link" on:click={(e) => viewOnPlatform(commit.hash, e)} title="View on platform">
                <svg viewBox="0 0 16 16" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round" width="12" height="12">
                  <path d="M6 3H3a1 1 0 0 0-1 1v8a1 1 0 0 0 1 1h8a1 1 0 0 0 1-1V9"/>
                  <path d="M10 1h5v5"/>
                  <path d="M8 8l7-7"/>
                </svg>
              </button>
            {/if}
          </div>
          {#if expandedHash === commit.hash}
            <div class="commit-detail">
              <code>{commit.hash} — {commit.message} ({commit.time})</code>
            </div>
          {/if}
        </li>
      {/each}
    </ul>
  {/if}
</div>

<style>
  .commits {
    border: 1px solid var(--border);
    border-radius: 6px;
    overflow: hidden;
  }

  .header {
    padding: 8px 12px;
    font-size: 0.75rem;
    font-weight: 600;
    text-transform: uppercase;
    letter-spacing: 0.05em;
    color: var(--muted);
    background: var(--surface);
    border-bottom: 1px solid var(--border);
  }

  .empty {
    padding: 16px 12px;
    color: var(--muted);
    font-size: 0.82rem;
  }

  ul {
    list-style: none;
    margin: 0;
    padding: 0;
  }

  li {
    border-bottom: 1px solid var(--border);
  }

  li:last-child {
    border-bottom: none;
  }

  .commit-row {
    display: flex;
    align-items: center;
    gap: 10px;
    padding: 7px 12px;
    cursor: pointer;
    transition: background 0.1s;
    font-size: 0.82rem;
  }

  .commit-row:hover {
    background: rgba(255, 255, 255, 0.02);
  }

  .hash {
    font-family: var(--font-mono);
    font-size: 0.75rem;
    color: var(--accent);
    cursor: pointer;
    flex-shrink: 0;
    transition: opacity 0.15s;
  }

  .hash:hover {
    opacity: 0.7;
  }

  .message {
    flex: 1;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
    color: var(--text);
  }

  .time {
    font-size: 0.75rem;
    color: var(--muted);
    flex-shrink: 0;
  }

  .author {
    font-size: 0.75rem;
    color: var(--muted);
    flex-shrink: 0;
    max-width: 100px;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .platform-link {
    display: flex;
    align-items: center;
    justify-content: center;
    width: 20px;
    height: 20px;
    padding: 0;
    color: var(--muted);
    background: none;
    border: none;
    cursor: pointer;
    transition: color 0.15s;
    flex-shrink: 0;
  }

  .platform-link:hover {
    color: var(--accent);
  }

  .commit-detail {
    padding: 6px 12px 10px 34px;
    font-size: 0.8rem;
    color: var(--muted);
  }

  .commit-detail code {
    font-family: var(--font-mono);
    font-size: 0.78rem;
    background: var(--surface);
    padding: 4px 8px;
    border-radius: 3px;
    display: block;
    overflow-x: auto;
  }
</style>
