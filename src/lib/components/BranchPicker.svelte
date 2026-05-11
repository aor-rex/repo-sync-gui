<script>
  export let branches = [];
  export let current = 'main';
  export let onChange = () => {};

  let open = false;

  function pick(branch) {
    if (branch === current) return;
    open = false;
    onChange(branch);
  }

  // Close dropdown on outside click
  function handleKeydown(e) {
    if (e.key === 'Escape') open = false;
  }
</script>

<div class="picker" on:keydown={handleKeydown} on:click|stopPropagation={() => {}}>
  <button class="trigger" on:click={() => open = !open} aria-haspopup="listbox" aria-expanded={open}>
    <svg class="branch-icon" viewBox="0 0 16 16" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round">
      <circle cx="5" cy="3" r="2"/>
      <circle cx="12" cy="7" r="2"/>
      <circle cx="5" cy="13" r="2"/>
      <path d="M5 5v6M5 9h7"/>
    </svg>
    <span>{current}</span>
    <svg class="chevron" viewBox="0 0 16 16" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round">
      <polyline points="4 6 8 10 12 6"/>
    </svg>
  </button>

  {#if open}
    <div class="dropdown" role="listbox" tabindex="-1">
      {#each branches as branch}
        <button
          class="option"
          class:active={branch === current}
          on:click={() => pick(branch)}
          role="option"
          aria-selected={branch === current}
        >
          <span>{branch}</span>
          {#if branch === current}
            <span class="check">✓</span>
          {/if}
        </button>
      {/each}
    </div>
  {/if}
</div>

<style>
  .picker {
    position: relative;
    display: inline-block;
  }

  .trigger {
    display: inline-flex;
    align-items: center;
    gap: 6px;
    padding: 5px 10px;
    font-size: 0.8rem;
    font-family: var(--font-mono);
    color: var(--text);
    background: var(--surface);
    border: 1px solid var(--border);
    border-radius: 4px;
    cursor: pointer;
    transition: border-color 0.15s;
  }

  .trigger:hover {
    border-color: var(--muted);
  }

  .branch-icon {
    color: var(--muted);
  }

  .chevron {
    color: var(--muted);
    width: 12px;
    height: 12px;
    transition: transform 0.15s;
  }

  .dropdown {
    position: absolute;
    top: calc(100% + 4px);
    left: 0;
    min-width: 200px;
    max-height: 220px;
    overflow-y: auto;
    background: var(--surface);
    border: 1px solid var(--border);
    border-radius: 6px;
    padding: 4px 0;
    z-index: 100;
    box-shadow: 0 4px 12px rgba(0, 0, 0, 0.3);
  }

  .option {
    display: flex;
    align-items: center;
    justify-content: space-between;
    width: 100%;
    padding: 5px 12px;
    font-size: 0.8rem;
    font-family: var(--font-mono);
    color: var(--text);
    background: none;
    border: none;
    cursor: pointer;
    text-align: left;
    transition: background 0.1s;
  }

  .option:hover {
    background: rgba(255, 255, 255, 0.03);
  }

  .option.active {
    color: var(--accent);
  }

  .check {
    color: var(--accent);
    font-size: 0.75rem;
    margin-left: 12px;
  }
</style>
