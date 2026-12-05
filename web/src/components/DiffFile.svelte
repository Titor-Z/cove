<script>
  // 单个文件的差异卡片：折叠头、按需加载的区块与虚拟滚动。
  import Icon from './Icon.svelte';
  import { projectPath } from '../lib/router.svelte.js';
  import { withLineNumbers } from '../lib/diff.js';

  let {
    repository,
    file,
    hunks = [],
    open = false,
    pending = false,
    highlighted = null,
    headId = '',
    ontoggle,
  } = $props();

  // 改动类型的中文标记。
  const STATUS_LABELS = { added: '新增', deleted: '删除', modified: '修改', renamed: '重命名' };

  // 行类型对应的行首标记。
  const LINE_MARKS = { addition: '+', deletion: '-', context: ' ' };

  // 固定行高，虚拟滚动以此计算可见范围。
  const ROW_HEIGHT = 20;

  let scrollTop = $state(0);
  let viewport = $state(480);

  // 补上行号与字符级差异。
  const blocks = $derived(withLineNumbers(hunks));

  // 区块头与差异行压平成统一的行，便于虚拟滚动。
  const rows = $derived.by(() => {
    const list = [];
    for (const hunk of blocks) {
      list.push({
        kind: 'hunk',
        text: `@@ -${hunk.before_start},${hunk.before_len} +${hunk.after_start},${hunk.after_len} @@`,
      });
      for (const line of hunk.lines) {
        list.push({ kind: 'line', line });
      }
    }
    return list;
  });

  // 可见范围，前后各多渲染若干行减少滚动白屏。
  const start = $derived(Math.max(0, Math.floor(scrollTop / ROW_HEIGHT) - 8));
  const end = $derived(
    Math.min(rows.length, start + Math.ceil(viewport / ROW_HEIGHT) + 16),
  );
  const visible = $derived(rows.slice(start, end));

  /// 行号与标记列的配色，改动只在左侧栏体现，正文交给语法高亮。
  function gutterClass(kind) {
    if (kind === 'addition') return 'bg-success-soft text-success-strong';
    if (kind === 'deletion') return 'bg-danger-soft text-danger-strong';
    return 'text-ink-400';
  }

  /// 字符级差异的高亮底色。
  function segmentClass(kind) {
    return kind === 'addition' ? 'bg-success-line' : 'bg-danger-line';
  }

  /// 某行对应的彩色 token，未高亮时返回 `null`。
  function lineTokens(line) {
    if (!highlighted) return null;
    const tokens = line.kind === 'deletion' ? highlighted.old : highlighted.new;
    const number = line.kind === 'deletion' ? line.beforeNo : line.afterNo;
    return tokens?.[(number ?? 0) - 1] ?? null;
  }
</script>

<section class="surface-card overflow-hidden">
  <div class="flex flex-wrap items-center gap-2 border-b border-line-soft bg-surface-muted px-4 py-2.5">
    <button
      type="button"
      class="flex min-w-0 items-center gap-2 text-left"
      onclick={() => ontoggle?.(file)}
      aria-expanded={open}
    >
      <Icon
        name={open ? 'chevron-down' : 'chevron-right'}
        size={13}
        class="shrink-0 text-ink-400"
      />
      <span class="badge">{STATUS_LABELS[file.status] ?? file.status}</span>
      <span class="min-w-0 break-all text-[13px] font-medium text-ink-900">
        {#if file.previous_path}
          <span class="text-ink-400">{file.previous_path} →</span>
        {/if}
        {file.path}
      </span>
    </button>
    <span class="font-mono text-[11.5px] text-ink-500">+{file.additions} −{file.deletions}</span>
    <div class="ml-auto flex items-center gap-3">
      {#if file.status !== 'deleted'}
        <a
          href={projectPath(repository.owner, repository.name, 'blob', {
            path: file.path,
            ref: headId,
          })}
          class="text-[12px] font-medium text-brand-700 hover:underline"
        >
          查看文件
        </a>
      {/if}
    </div>
  </div>

  {#if file.binary}
    <p class="px-4 py-4 text-[12.5px] text-ink-500">二进制文件或体积过大，不提供行级差异。</p>
  {:else if open}
    {#if pending && hunks.length === 0}
      <div class="space-y-2 px-4 py-3">
        {#each Array(4) as _, row (row)}
          <div
            class="h-3 animate-pulse rounded bg-surface-inset"
            style="width:{35 + ((row * 17) % 55)}%"
          ></div>
        {/each}
      </div>
    {:else if rows.length === 0}
      <p class="px-4 py-4 text-[12.5px] text-ink-500">没有行级差异。</p>
    {:else}
      <div
        class="overflow-auto"
        style="max-height:60vh"
        bind:clientHeight={viewport}
        onscroll={(event) => (scrollTop = event.currentTarget.scrollTop)}
      >
        <div class="min-w-max font-mono text-[12px]" style="height:{rows.length * ROW_HEIGHT}px">
          <div style="transform:translateY({start * ROW_HEIGHT}px)">
            {#each visible as row, index (start + index)}
              {#if row.kind === 'hunk'}
                <div
                  class="bg-surface-inset px-4 text-[11.5px] text-ink-500"
                  style="height:{ROW_HEIGHT}px;line-height:{ROW_HEIGHT}px"
                >
                  {row.text}
                </div>
              {:else}
                <div
                  class="grid grid-cols-[2.5rem_2.5rem_1.25rem_1fr]"
                  style="height:{ROW_HEIGHT}px;line-height:{ROW_HEIGHT}px"
                >
                  <span class="select-none pr-2 text-right {gutterClass(row.line.kind)}"
                    >{row.line.beforeNo ?? ''}</span
                  >
                  <span class="select-none pr-2 text-right {gutterClass(row.line.kind)}"
                    >{row.line.afterNo ?? ''}</span
                  >
                  <span class="select-none text-center {gutterClass(row.line.kind)}"
                    >{LINE_MARKS[row.line.kind] ?? ' '}</span
                  >
                  <span class="whitespace-pre pr-4 pl-2 text-ink-700"
                    >{#if lineTokens(row.line)}{#each lineTokens(row.line) as token, tokenIndex (
                        tokenIndex
                      )}<span class="tok" style={token.style}>{token.text}</span>{/each}{:else if row.line.segments}{#each row.line.segments as segment, segmentIndex (
                        segmentIndex
                      )}{#if segment.changed}<span class="rounded-sm {segmentClass(row.line.kind)}"
                            >{segment.text}</span
                          >{:else}{segment.text}{/if}{/each}{:else}{row.line.text || ' '}{/if}</span
                  >
                </div>
              {/if}
            {/each}
          </div>
        </div>
      </div>
      {#if file.truncated}
        <p class="border-t border-line-faint px-4 py-2 text-[12px] text-warning">
          差异过大，仅展示前 4000 行。
        </p>
      {/if}
    {/if}
  {/if}
</section>
