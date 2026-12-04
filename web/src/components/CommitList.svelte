<script>
  // 提交历史列表，支持分页与分支切换。
  import Icon from './Icon.svelte';
  import BranchSelect from './BranchSelect.svelte';
  import { api } from '../lib/api.js';
  import { projectPath, navigate } from '../lib/router.svelte.js';
  import {
    absoluteTime,
    avatarColor,
    commitBody,
    commitTitle,
    initials,
    relativeTime,
    shortSha,
  } from '../lib/format.js';

  let { repository, ref = '' } = $props();

  let branches = $state([]);
  let commits = $state([]);
  let loading = $state(true);
  let loadingMore = $state(false);
  let error = $state('');

  // 每页条数。
  const PAGE_SIZE = 30;

  // 当前分支。
  const activeRef = $derived(
    ref || branches.find((branch) => branch.is_default)?.name || repository.default_branch,
  );

  $effect(() => {
    // 分支列表只需按仓库加载一次。
    const repoId = repository.id;
    const controller = new AbortController();
    branches = [];

    api
      .branches(repository.owner, repository.name, controller.signal)
      .then((data) => (branches = data))
      .catch(() => (branches = []));

    return () => controller.abort();
  });

  $effect(() => {
    // 分支变化时重置并加载第一页。
    const repoId = repository.id;
    const revision = activeRef;
    const controller = new AbortController();
    loading = true;
    error = '';
    commits = [];

    api
      .commits(
        repository.owner,
        repository.name,
        { ref: revision, skip: 0, limit: PAGE_SIZE },
        controller.signal,
      )
      .then((data) => {
        commits = data;
        loading = false;
      })
      .catch((cause) => {
        if (cause.name === 'AbortError') return;
        error = cause.message;
        loading = false;
      });

    return () => controller.abort();
  });

  /// 切换分支。
  function switchBranch(branch) {
    navigate(projectPath(repository.owner, repository.name, 'commits', { ref: branch }));
  }

  /// 加载更多提交。
  async function loadMore() {
    loadingMore = true;
    try {
      const data = await api.commits(repository.owner, repository.name, {
        ref: activeRef,
        skip: commits.length,
        limit: PAGE_SIZE,
      });
      commits = [...commits, ...data];
    } catch (cause) {
      error = cause.message;
    } finally {
      loadingMore = false;
    }
  }
</script>

<div>
  <div class="mb-3 flex flex-wrap items-center justify-between gap-2">
    <div class="flex items-center gap-2">
      <BranchSelect branches={branches} value={activeRef} onchange={switchBranch} />
      <span class="text-[12.5px] text-ink-400">的提交</span>
    </div>
    <div class="flex items-center gap-3">
      {#if commits.length > 0}
        <span class="text-[12px] text-ink-400">已显示 {commits.length} 条</span>
      {/if}
      <a
        href={projectPath(repository.owner, repository.name, 'compare', {
          from: `${activeRef}~1`,
          to: activeRef,
        })}
        class="btn btn-secondary btn-sm"
      >
        对比
      </a>
    </div>
  </div>

  {#if error}
    <div class="rounded-lg border border-line-soft px-5 py-10 text-center">
      <p class="text-[14px] font-medium">无法读取提交</p>
      <p class="mt-1 text-[13px] text-ink-500">{error}</p>
    </div>
  {:else if loading}
    <div class="overflow-hidden rounded-lg border border-line-soft divide-y divide-line-faint">
      {#each Array(5) as _, index (index)}
        <div class="flex items-center gap-3 px-4 py-3.5">
          <div class="h-8 w-8 animate-pulse rounded-full bg-surface-strong"></div>
          <div class="flex-1 space-y-2">
            <div class="h-3.5 w-1/2 animate-pulse rounded bg-surface-strong"></div>
            <div class="h-3 w-1/3 animate-pulse rounded bg-surface-inset"></div>
          </div>
        </div>
      {/each}
    </div>
  {:else if commits.length === 0}
    <div class="rounded-lg border border-line-soft px-5 py-14 text-center">
      <p class="text-[14px] font-medium">这个分支还没有提交</p>
      <p class="mt-1 text-[13px] text-ink-500">推送代码后，提交记录会出现在这里。</p>
    </div>
  {:else}
    <div class="overflow-hidden rounded-lg border border-line-soft divide-y divide-line-faint">
      {#each commits as commit (commit.id)}
        <article class="flex items-start gap-3 px-4 py-3 transition hover:bg-surface-hover">
          <span
            class="mt-0.5 grid h-8 w-8 shrink-0 place-items-center rounded-full text-[11px] font-semibold text-white"
            style="background:{avatarColor(commit.author_name)}"
            title={commit.author_name}
          >
            {initials(commit.author_name)}
          </span>

          <div class="min-w-0 flex-1">
            <a
              href={projectPath(repository.owner, repository.name, 'commit', {
                path: commit.id,
                ref: activeRef,
              })}
              class="break-words text-[13.5px] font-medium leading-snug text-ink-900 hover:text-brand-700"
            >
              {commitTitle(commit.message) || '(无提交信息)'}
            </a>
            {#if commitBody(commit.message)}
              <p class="mt-0.5 line-clamp-2 whitespace-pre-line break-words text-[12.5px] leading-relaxed text-ink-500">
                {commitBody(commit.message)}
              </p>
            {/if}
            <div class="mt-1.5 flex flex-wrap items-center gap-x-2 gap-y-1 text-[11.5px] text-ink-400">
              <span class="font-medium text-ink-500">{commit.author_name}</span>
              <span>提交于</span>
              <span title={absoluteTime(commit.committed_at)}>{relativeTime(commit.committed_at)}</span>
              {#if commit.parents.length > 1}
                <span class="badge">合并提交</span>
              {/if}
            </div>
          </div>

          <div class="flex shrink-0 items-center gap-1.5 pt-0.5">
            <a
              href={projectPath(repository.owner, repository.name, 'commit', {
                path: commit.id,
                ref: activeRef,
              })}
              class="rounded border border-line-soft bg-surface-muted px-1.5 py-0.5 font-mono text-[11px] text-ink-500 hover:text-brand-700"
              title={commit.id}
            >
              {shortSha(commit.id)}
            </a>
          </div>
        </article>
      {/each}
    </div>

    {#if commits.length > 0 && commits.length % PAGE_SIZE === 0}
      <div class="mt-3 flex justify-center">
        <button type="button" class="btn btn-secondary" onclick={loadMore} disabled={loadingMore}>
          {loadingMore ? '加载中…' : '加载更多'}
        </button>
      </div>
    {/if}
  {/if}
</div>
