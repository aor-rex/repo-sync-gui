<script>
  import ActivityBar from '$lib/components/ActivityBar.svelte';
  import SidePanel from '$lib/components/SidePanel.svelte';
  import { activeSection } from '$lib/stores/navigation.svelte.js';
  import '../app.css';

  $: section = $activeSection;
  $: showSidePanel = section === 'repos' || section === 'history' || section === 'settings';
</script>

<div class="app">
  <ActivityBar />
  {#if showSidePanel}
    <SidePanel />
  {/if}
  <main class="main" class:with-panel={showSidePanel}>
    <slot />
  </main>
</div>
