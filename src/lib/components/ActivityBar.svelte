<script>
  import { activeSection, selectedRepo } from '$lib/stores/navigation.svelte.js';
  import { goto } from '$app/navigation';
  import DashboardIcon from './icons/Dashboard.svelte';
  import FolderIcon from './icons/Folder.svelte';
  import ClockIcon from './icons/Clock.svelte';
  import GearIcon from './icons/Gear.svelte';

  const topItems = [
    { id: 'dashboard', tooltip: 'Dashboard', path: '/dashboard', Icon: DashboardIcon },
    { id: 'repos', tooltip: 'Repositories', path: '/repos', Icon: FolderIcon },
    { id: 'history', tooltip: 'History', path: '/history', Icon: ClockIcon },
  ];

  const bottomItems = [
    { id: 'settings', tooltip: 'Settings', path: '/settings', Icon: GearIcon },
  ];

  function select(item) {
    activeSection.set(item.id);
    selectedRepo.set(null);
    goto(item.path);
  }
</script>

<aside class="activity-bar">
  {#each topItems as item}
    <button
      class:active={$activeSection === item.id}
      data-tooltip={item.tooltip}
      on:click={() => select(item)}
      aria-label={item.tooltip}
    >
      <svelte:component this={item.Icon} />
    </button>
  {/each}

  <div class="spacer"></div>

  {#each bottomItems as item}
    <button
      class:active={$activeSection === item.id}
      data-tooltip={item.tooltip}
      on:click={() => select(item)}
      aria-label={item.tooltip}
    >
      <svelte:component this={item.Icon} />
    </button>
  {/each}

  <div class="logo">
    <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round">
      <polygon points="12 2 22 8.5 22 15.5 12 22 2 15.5 2 8.5 12 2"/>
      <line x1="12" y1="22" x2="12" y2="15.5"/>
      <polyline points="22 8.5 12 15.5 2 8.5"/>
      <polyline points="2 15.5 12 8.5 22 15.5"/>
      <line x1="12" y1="2" x2="12" y2="8.5"/>
    </svg>
  </div>
</aside>

<style>
  .activity-bar {
    width: var(--activity-bar-width);
    min-width: var(--activity-bar-width);
    background: var(--activity-bar);
    border-right: 1px solid var(--border);
    display: flex;
    flex-direction: column;
    align-items: center;
    padding: 12px 0 8px;
    user-select: none;
    gap: 4px;
    height: 100vh;
  }

  .spacer { flex: 1; min-height: 8px; }

  .logo {
    padding: 8px 0 16px;
    color: var(--accent);
    display: flex;
    align-items: center;
    justify-content: center;
    cursor: default;
  }

  .logo svg {
    width: 22px;
    height: 22px;
  }

  button {
    display: flex;
    align-items: center;
    justify-content: center;
    width: 40px;
    height: 40px;
    color: var(--muted);
    border-radius: 6px;
    transition: color 0.15s, background 0.15s;
    position: relative;
    cursor: pointer;
    border: none;
    background: none;
  }

  button :global(svg) {
    width: 22px;
    height: 22px;
  }

  button:hover {
    color: var(--text);
    background: rgba(255, 255, 255, 0.05);
  }

  button.active {
    color: var(--accent);
  }

  button.active::before {
    content: '';
    position: absolute;
    left: -4px;
    top: 50%;
    transform: translateY(-50%);
    width: 2px;
    height: 20px;
    background: var(--accent);
    border-radius: 1px;
  }

  button[data-tooltip]::after {
    content: attr(data-tooltip);
    position: absolute;
    left: calc(100% + 8px);
    top: 50%;
    transform: translateY(-50%);
    background: var(--surface);
    color: var(--text);
    padding: 4px 10px;
    border-radius: 4px;
    font-size: 0.8rem;
    white-space: nowrap;
    pointer-events: none;
    opacity: 0;
    transition: opacity 0.15s;
    border: 1px solid var(--border);
    z-index: 100;
  }

  button[data-tooltip]:hover::after {
    opacity: 1;
  }
</style>
