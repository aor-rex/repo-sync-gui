<script>
  import TreeNode from './TreeNode.svelte';

  export let nodes = [];
  export let onFileSelect = () => {};

  $: tree = buildTree(nodes);

  function buildTree(nodes) {
    const root = { children: new Map(), files: [] };
    for (const node of nodes) {
      if (node.kind === 'blob') {
        const parts = node.path.split('/');
        const fileName = parts.pop();
        let current = root;
        for (const part of parts) {
          if (!current.children.has(part)) {
            current.children.set(part, { name: part, children: new Map(), files: [] });
          }
          current = current.children.get(part);
        }
        current.files.push({ name: fileName, path: node.path });
      }
    }
    return root;
  }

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

<div class="file-tree">
  {#if tree.children.size === 0 && tree.files.length === 0}
    <div class="empty">No files in this branch</div>
  {:else}
    {#each Array.from(tree.children.entries()) as [name, child]}
      <TreeNode name={name} node={child} {onFileSelect} depth={0} />
    {/each}
    {#each tree.files as file}
      <button class="file-item" style="padding-left: {12}px" on:click={() => onFileSelect(file)}>
        <span class="dot" style="background: {getFileColor(file.name)}"></span>
        <span class="file-name">{file.name}</span>
      </button>
    {/each}
  {/if}
</div>

<style>
  .file-tree { font-size: 0.82rem; }
  .empty { padding: 14px 12px; color: var(--muted); font-size: 0.8rem; }
  .file-item { display: flex; align-items: center; gap: 6px; width: 100%; padding: 3px 12px; background: none; border: none; cursor: pointer; color: var(--text); border-radius: 3px; transition: background 0.1s; text-align: left; }
  .file-item:hover { background: rgba(255, 255, 255, 0.03); }
  .dot { width: 6px; height: 6px; border-radius: 50%; flex-shrink: 0; }
  .file-name { overflow: hidden; text-overflow: ellipsis; white-space: nowrap; font-size: 0.82rem; }
</style>
