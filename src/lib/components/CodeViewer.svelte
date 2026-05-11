<script>
  import hljs from 'highlight.js/lib/core';
  import python from 'highlight.js/lib/languages/python';
  import javascript from 'highlight.js/lib/languages/javascript';
  import typescript from 'highlight.js/lib/languages/typescript';
  import rust from 'highlight.js/lib/languages/rust';
  import bash from 'highlight.js/lib/languages/bash';
  import yaml from 'highlight.js/lib/languages/yaml';
  import json from 'highlight.js/lib/languages/json';
  import xml from 'highlight.js/lib/languages/xml';
  import markdown from 'highlight.js/lib/languages/markdown';
  import css from 'highlight.js/lib/languages/css';
  import plaintext from 'highlight.js/lib/languages/plaintext';

  hljs.registerLanguage('python', python);
  hljs.registerLanguage('javascript', javascript);
  hljs.registerLanguage('typescript', typescript);
  hljs.registerLanguage('rust', rust);
  hljs.registerLanguage('bash', bash);
  hljs.registerLanguage('yaml', yaml);
  hljs.registerLanguage('json', json);
  hljs.registerLanguage('html', xml);
  hljs.registerLanguage('markdown', markdown);
  hljs.registerLanguage('css', css);
  hljs.registerLanguage('plaintext', plaintext);

  export let fileName = '';
  export let content = '';
  export let onCopy = () => {};

  const extMap = {
    py: 'python', js: 'javascript', ts: 'typescript',
    rs: 'rust', sh: 'bash', bash: 'bash',
    yaml: 'yaml', yml: 'yaml',
    json: 'json',
    html: 'html', htm: 'html', xml: 'xml',
    md: 'markdown',
    css: 'css',
    toml: 'python', // close enough syntax
  };

  $: ext = fileName.split('.').pop().toLowerCase();
  $: lang = extMap[ext] || 'plaintext';
  $: highlighted = content && hljs.getLanguage(lang)
    ? hljs.highlight(content, { language: lang }).value
    : content
        .replace(/&/g, '&amp;')
        .replace(/</g, '&lt;')
        .replace(/>/g, '&gt;');

  $: lines = highlighted.split('\n');

  function copyContent() {
    navigator.clipboard?.writeText(content);
    onCopy();
  }
</script>

<div class="code-viewer">
  <div class="header">
    <span class="file-name">{fileName || 'No file selected'}</span>
    <div class="actions">
      <button class="btn" on:click={copyContent} title="Copy to clipboard">
        <svg viewBox="0 0 16 16" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round" width="14" height="14">
          <rect x="5" y="5" width="9" height="9" rx="1"/>
          <path d="M3 11V3a1 1 0 0 1 1-1h8"/>
        </svg>
      </button>
    </div>
  </div>

  {#if content}
    <div class="code-body">
      <table>
        {#each lines as line, i}
          <tr>
            <td class="line-num">{i + 1}</td>
            <td class="line-content"><span class="code-text">{@html line || '&nbsp;'}</span></td>
          </tr>
        {/each}
      </table>
    </div>
  {:else}
    <div class="empty">Click a file to view its contents</div>
  {/if}
</div>

<style>
  :global(.code-body .hljs) {
    background: transparent !important;
    padding: 0 !important;
    color: inherit !important;
  }
  :global(.code-body .hljs-keyword) { color: #c678dd !important; }
  :global(.code-body .hljs-string) { color: #98c379 !important; }
  :global(.code-body .hljs-comment) { color: #5c6370 !important; font-style: italic; }
  :global(.code-body .hljs-function) { color: #61afef !important; }
  :global(.code-body .hljs-number) { color: #d19a66 !important; }
  :global(.code-body .hljs-title) { color: #61afef !important; }
  :global(.code-body .hljs-params) { color: #e06c75 !important; }
  :global(.code-body .hljs-built_in) { color: #e5c07b !important; }
  :global(.code-body .hljs-type) { color: #e5c07b !important; }
  :global(.code-body .hljs-meta) { color: #56b6c2 !important; }
  :global(.code-body .hljs-operator) { color: #56b6c2 !important; }
  :global(.code-body .hljs-punctuation) { color: #abb2bf !important; }

  .code-viewer {
    border: 1px solid var(--border);
    border-radius: 6px;
    overflow: hidden;
  }

  .header {
    display: flex;
    align-items: center;
    justify-content: space-between;
    padding: 8px 14px;
    background: var(--surface);
    border-bottom: 1px solid var(--border);
  }

  .file-name {
    font-size: 0.82rem;
    font-weight: 500;
    color: var(--text);
  }

  .actions {
    display: flex;
    gap: 6px;
  }

  .btn {
    display: flex;
    align-items: center;
    justify-content: center;
    width: 28px;
    height: 28px;
    color: var(--muted);
    background: none;
    border: 1px solid var(--border);
    border-radius: 4px;
    cursor: pointer;
    transition: color 0.15s, background 0.15s;
  }

  .btn:hover {
    color: var(--text);
    background: var(--border);
  }

  .code-body {
    font-family: var(--font-mono);
    font-size: 0.8rem;
    line-height: 1.6;
    max-height: 400px;
    overflow: auto;
    background: var(--bg);
  }

  table {
    width: 100%;
    border-collapse: collapse;
  }

  .line-num {
    width: 50px;
    min-width: 50px;
    padding: 0 10px 0 0;
    text-align: right;
    color: var(--border);
    user-select: none;
    vertical-align: top;
    border-right: 1px solid var(--border);
    white-space: nowrap;
    font-size: 0.8rem;
  }

  .line-content {
    padding: 0 14px;
    white-space: pre;
    width: 100%;
    vertical-align: top;
  }

  .code-text {
    color: var(--text);
  }

  .empty {
    padding: 40px 20px;
    text-align: center;
    color: var(--muted);
    font-size: 0.85rem;
  }
</style>
