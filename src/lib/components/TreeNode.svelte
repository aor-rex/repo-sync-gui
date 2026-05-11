<script>
  import TreeNode from './TreeNode.svelte';

  export let name;
  export let node;
  export let onFileSelect;
  export let depth = 0;

  const fileColors = {
    py: '#3572A5', js: '#f7df1e', ts: '#3178c6',
    toml: '#9c4221', yaml: '#cb171e', yml: '#cb171e',
    md: '#083fa1', sh: '#89e051', json: '#a0a0a0',
    rs: '#dea584', css: '#563d7c', html: '#e34c26',
  };

  function getFileColor(name) {
    return fileColors[name.split('.').pop().toLowerCase()] || 'var(--muted)';
  }
</script>

<details class="folder">
  <summary class="folder-summary" style="padding-left: {12 + depth * 12}px">
    <svg class="chevron" viewBox="0 0 16 16" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" width="12" height="12">
      <polyline points="5 3 9 8 5 13"/>
    </svg>
    <svg class="folder-icon" viewBox="0 0 16 16" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round" width="14" height="14">
      <path class="closed" d="M14 13a1 1 0 0 1-1 1H3a1 1 0 0 1-1-1V3a1 1 0 0 1 1-1h4l2 2h5a1 1 0 0 1 1 1z"/>
      <path class="open" d="M14 13a1 1 0 0 1-1 1H3a1 1 0 0 1-1-1V5a1 1 0 0 1 1-1h2l1 2h8a1 1 0 0 1 1 1z"/>
    </svg>
    <span class="folder-name">{name}</span>
  </summary>
  <div class="folder-contents">
    {#each Array.from(node.children.entries()) as [childName, childNode]}
      <TreeNode name={childName} node={childNode} {onFileSelect} depth={depth + 1} />
    {/each}
    {#each node.files as file}
      <button class="file-item" on:click={() => onFileSelect(file)}>
        <span class="dot" style="background: {getFileColor(file.name)}"></span>
        <span class="file-name">{file.name}</span>
      </button>
    {/each}
  </div>
</details>

<style>
  details.folder { border: none; }
  details.folder[open] > summary .chevron { transform: rotate(90deg); }
  .folder-summary { display: flex; align-items: center; gap: 3px; cursor: pointer; list-style: none; color: var(--text); border-radius: 3px; transition: background 0.1s; }
  .folder-summary::-webkit-details-marker { display: none; }
  .folder-summary:hover { background: rgba(255, 255, 255, 0.02); }
  .chevron { color: var(--muted); flex-shrink: 0; transition: transform 0.15s; width: 12px; height: 12px; }
  .folder-icon { color: var(--muted); flex-shrink: 0; width: 14px; height: 14px; }
  .folder-icon .open { display: none; }
  details.folder[open] > summary .folder-icon .open { display: block; }
  details.folder[open] > summary .folder-icon .closed { display: none; }
  .folder-name { font-weight: 500; font-size: 0.82rem; }
  .folder-contents { padding-left: 0; }
  .file-item { display: flex; align-items: center; gap: 6px; width: 100%; padding: 3px 12px; background: none; border: none; cursor: pointer; color: var(--text); border-radius: 3px; transition: background 0.1s; text-align: left; }
  .file-item:hover { background: rgba(255, 255, 255, 0.03); }
  .dot { width: 6px; height: 6px; border-radius: 50%; flex-shrink: 0; }
  .file-name { overflow: hidden; text-overflow: ellipsis; white-space: nowrap; font-size: 0.82rem; }
</style>
