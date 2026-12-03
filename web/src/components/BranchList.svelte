<script>
  // 分支列表。
  import Icon from './Icon.svelte';
  import CopyButton from './CopyButton.svelte';
  import { api } from '../lib/api.js';
  import { projectPath } from '../lib/router.svelte.js';
  import { relativeTime, shortSha } from '../lib/format.js';

  let { repository } = $props();

  let branches = $state([]);
  let loading = $state(true);
  let error = $state('');

  $effect(() => {
    // 仓库变化时重新读取分支。
    const repoId = repository.id;
    const controller = new AbortController();
    loading = true;
    error = '';

    api
      .branches(repository.owner, repository.name, controller.signal)
      .then((data) => {
        branches = [...data].sort((left, right) => {
          if (left.is_default !== right.is_default) return left.is_default ? -1 : 1;
          return left.name.localeCompare(right.name);
        });
        loading = false;
      })
      .catch((cause) => {
        if (cause.name === 'AbortError') return;
        error = cause.message;
        loading = false;
      });

    return () => controller.abort();
  });
</script>

<div class="rise">
  <div class="mb-3 flex items-center justify-between">
    <h1 class="text-[15px] font-semibold">分支</h1>
    {#if !loading}
      <span class="text-[12px] text-ink-400">{branches.length} 个分支</span>
    {/if}
  </div>

  {#if error}
    <div class="card px-5 py-10 text-center">
      <p class="text-[14px] font-medium">无法读取分支</p>
      <p class="mt-1 text-[13px] text-ink-500">{error}</p>
    </div>
  {:else if loading}
    <div class="card divide-y divide-line-faint">
      {#each Array(3) as _, index (index)}
        <div class="flex items-center gap-3 px-4 py-3.5">
          <div class="h-4 w-32 animate-pulse rounded bg-surface-strong"></div>
        </div>
      {/each}
    </div>
  {:else if branches.length === 0}
    <div class="card px-5 py-14 text-center">
      <p class="text-[14px] font-medium">暂无分支</p>
      <p class="mt-1 text-[13px] text-ink-500">推送第一个分支后，这里会显示分支列表。</p>
    </div>
  {:else}
    <div class="card divide-y divide-line-faint overflow-hidden">
      {#each branches as branch (branch.name)}
        <div class="flex flex-wrap items-center gap-3 px-4 py-3 transition hover:bg-surface-muted">
          <Icon name="branch" size={15} class="shrink-0 text-ink-400" />
          <a
            href={projectPath(repository.owner, repository.name, 'code', { ref: branch.name })}
            class="min-w-0 flex-1 truncate text-[13px] font-medium text-ink-800 hover:text-brand-700 hover:underline"
          >
            {branch.name}
          </a>
          {#if branch.is_default}
            <span class="badge border-success-line bg-success-soft text-success-strong">默认</span>
          {/if}
          <span class="text-[11px] text-ink-400">更新于 {relativeTime(branch.committed_at)}</span>
          <code class="rounded-md border border-line bg-surface-muted px-2 py-1 font-mono text-[11px] text-ink-500">
            {shortSha(branch.target)}
          </code>
          <CopyButton value={branch.target} label="复制 SHA" compact />
        </div>
      {/each}
    </div>
  {/if}
</div>
