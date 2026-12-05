<script>
  // 单文件查看：面包屑、文件头、带行号的代码视图。
  import Icon from './Icon.svelte';
  import CopyButton from './CopyButton.svelte';
  import { api } from '../lib/api.js';
  import { highlightLines } from '../lib/highlight.js';
  import { projectPath } from '../lib/router.svelte.js';
  import { formatBytes } from '../lib/format.js';

  let { repository, ref = '', path = '' } = $props();

  let blob = $state(null);
  let loading = $state(true);
  let error = $state('');
  // 高亮结果；为空时降级为纯文本。
  let tokens = $state(null);

  // 当前展示的版本。
  const revision = $derived(ref || repository.default_branch);

  // 面包屑，逐级可点击。
  const crumbs = $derived(
    path.split('/').map((name, index, list) => ({
      name,
      path: list.slice(0, index + 1).join('/'),
    })),
  );

  // 代码行；去掉末尾换行产生的空行。
  const lines = $derived.by(() => {
    if (!blob || blob.is_binary) return [];
    const list = blob.content.split('\n');
    if (list.length > 0 && list[list.length - 1] === '') list.pop();
    return list;
  });

  $effect(() => {
    // 路径或版本变化时重新读取文件。
    const repoId = repository.id;
    const filePath = path;
    const revisionValue = revision;
    const controller = new AbortController();
    loading = true;
    error = '';
    blob = null;

    api
      .blob(
        repository.owner,
        repository.name,
        { ref: revisionValue, path: filePath },
        controller.signal,
      )
      .then((data) => {
        blob = data;
        loading = false;
      })
      .catch((cause) => {
        if (cause.name === 'AbortError') return;
        error = cause.message;
        loading = false;
      });

    return () => controller.abort();
  });
  $effect(() => {
    // 文件内容到位后按需高亮，旧结果不覆盖新文件。
    const content = blob && !blob.is_binary ? blob.content : null;
    const filePath = path;
    tokens = null;
    if (content === null) return;

    let alive = true;
    highlightLines(content, filePath)
      .then((result) => alive && (tokens = result))
      .catch(() => {});

    return () => {
      alive = false;
    };
  });
</script>

<div>
  <div class="mb-3 flex min-w-0 flex-wrap items-center gap-1 text-[13px]">
    <a
      href={projectPath(repository.owner, repository.name, 'code', { ref: revision })}
      class="shrink-0 rounded px-1.5 py-1 font-medium text-ink-700 hover:bg-surface-hover hover:text-brand-700"
    >
      {repository.name}
    </a>
    {#each crumbs as crumb, index (crumb.path)}
      <Icon name="chevron-right" size={11} class="shrink-0 text-ink-400" />
      {#if index === crumbs.length - 1}
        <span class="truncate rounded px-1.5 py-1 text-ink-500">{crumb.name}</span>
      {:else}
        <a
          href={projectPath(repository.owner, repository.name, 'tree', {
            path: crumb.path,
            ref: revision,
          })}
          class="truncate rounded px-1.5 py-1 text-ink-500 hover:bg-surface-hover hover:text-ink-800"
        >
          {crumb.name}
        </a>
      {/if}
    {/each}
  </div>

  {#if error}
    <div class="rounded-lg border border-line-soft px-5 py-10 text-center">
      <p class="text-[14px] font-medium">无法读取文件</p>
      <p class="mt-1 text-[13px] text-ink-500">{error}</p>
    </div>
  {:else}
    <div class="overflow-hidden rounded-lg border border-line-soft">
      <div class="flex flex-wrap items-center gap-2 border-b border-line-soft bg-surface-muted px-4 py-2.5">
        <Icon name="file" size={15} class="text-ink-400" />
        <span class="truncate text-[13px] font-medium">{blob?.name || path.split('/').pop()}</span>
        <span class="badge">
          <Icon name="branch" size={10} />
          {revision}
        </span>
        {#if blob}
          <span class="text-[11px] text-ink-400">{formatBytes(blob.size)}</span>
          <div class="ml-auto">
            <CopyButton value={blob.content} label="复制内容" />
          </div>
        {/if}
      </div>

      {#if loading}
        <div class="space-y-2.5 bg-code px-6 py-5">
          {#each Array(10) as _, index (index)}
            <div class="h-3 animate-pulse rounded bg-surface-inset" style="width:{30 + ((index * 17) % 60)}%"></div>
          {/each}
        </div>
      {:else if blob?.is_binary}
        <div class="flex flex-col items-center gap-2 px-6 py-16 text-center">
          <Icon name="file" size={22} class="text-ink-400" />
          <p class="text-[13px] font-medium">二进制文件</p>
          <p class="text-[12px] text-ink-400">{formatBytes(blob.size)}，不提供预览</p>
        </div>
      {:else}
        {#if blob?.truncated}
          <div class="border-b border-warning-line bg-warning-soft px-4 py-2 text-[12px] text-warning">
            文件较大，仅展示前 512 KB。
          </div>
        {/if}
        <div class="overflow-auto bg-code">
          <div class="min-w-full py-3 font-mono text-[12.5px] leading-[1.65] text-code-text">
            {#each tokens ?? lines as line, index (index)}
              <div class="grid grid-cols-[3.5rem_1fr] hover:bg-surface-inset">
                <span class="select-none pr-3 text-right text-code-muted">{index + 1}</span>
                <span class="whitespace-pre pr-6"
                  >{#if tokens}{#each line as token}<span class="tok" style={token.style}>{token.text}</span
                      >{/each}{:else}{line || ' '}{/if}</span
                >
              </div>
            {/each}
          </div>
        </div>
      {/if}
    </div>
  {/if}
</div>
