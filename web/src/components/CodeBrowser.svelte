<script>
  // 代码浏览：分支切换、目录表格、README 渲染。
  import Icon from './Icon.svelte';
  import BranchSelect from './BranchSelect.svelte';
  import { api } from '../lib/api.js';
  import { projectPath, navigate } from '../lib/router.svelte.js';
  import { session } from '../lib/session.svelte.js';
  import { formatBytes } from '../lib/format.js';
  import { renderMarkdown } from '../lib/markdown.js';
  import { onMount } from 'svelte';

  let { repository, ref = '', path = '' } = $props();

  let branches = $state([]);
  let tree = $state(null);
  let readme = $state(null);
  let loading = $state(true);
  let error = $state('');

  // 当前实际使用的分支：URL 未指定时回退到默认分支。
  const activeRef = $derived(
    ref || branches.find((branch) => branch.is_default)?.name || repository.default_branch,
  );

  // 路径面包屑，逐级可点击。
  const crumbs = $derived(
    path
      ? path.split('/').map((name, index, list) => ({
          name,
          path: list.slice(0, index + 1).join('/'),
        }))
      : [],
  );

  // 空仓库判定。
  const isEmpty = $derived(!loading && !error && branches.length === 0);

  $effect(() => {
    // 仓库切换时重新读取分支。
    const repoId = repository.id;
    const controller = new AbortController();
    branches = [];

    api
      .branches(repository.owner, repository.name, controller.signal)
      .then((data) => (branches = data))
      .catch((cause) => {
        if (cause.name !== 'AbortError') error = cause.message;
      });

    return () => controller.abort();
  });

  $effect(() => {
    // 分支或路径变化时读取目录内容。
    const repoId = repository.id;
    const revision = activeRef;
    const directory = path;
    const controller = new AbortController();
    loading = true;
    error = '';

    api
      .tree(
        repository.owner,
        repository.name,
        { ref: revision, path: directory },
        controller.signal,
      )
      .then((data) => {
        tree = data;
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
    // README 只在根目录读取。
    const repoId = repository.id;
    const revision = activeRef;
    const isRoot = path === '';
    const controller = new AbortController();
    readme = null;

    if (!isRoot) return () => controller.abort();

    api
      .readme(repository.owner, repository.name, { ref: revision }, controller.signal)
      .then((data) => (readme = data))
      .catch(() => (readme = null));

    return () => controller.abort();
  });

  /// 切换分支并保留当前路径。
  function switchBranch(branch) {
    const view = path ? 'tree' : 'code';
    navigate(projectPath(repository.owner, repository.name, view, { path, ref: branch }));
  }

  /// 跳转到目录。
  function openTree(target) {
    navigate(projectPath(repository.owner, repository.name, 'tree', { path: target, ref: activeRef }));
  }

  /// 跳转到文件。
  function openBlob(target) {
    navigate(projectPath(repository.owner, repository.name, 'blob', { path: target, ref: activeRef }));
  }

  /// 父目录地址。
  const parentPath = $derived(path.split('/').slice(0, -1).join('/'));
</script>

<div class="rise">
  <div class="mb-3 flex flex-wrap items-center gap-2">
    <BranchSelect branches={branches} value={activeRef} onchange={switchBranch} />

    <div class="flex min-w-0 items-center gap-1 text-[13px]">
      <a
        href={projectPath(repository.owner, repository.name, 'code', { ref: activeRef })}
        class="shrink-0 rounded px-1.5 py-1 font-medium text-ink-700 hover:bg-surface"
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
              ref: activeRef,
            })}
            class="truncate rounded px-1.5 py-1 text-ink-500 hover:bg-surface hover:text-ink-800"
          >
            {crumb.name}
          </a>
        {/if}
      {/each}
    </div>
  </div>

  {#if error}
    <div class="card px-5 py-10 text-center">
      <p class="text-[14px] font-medium">无法读取仓库内容</p>
      <p class="mt-1 text-[13px] text-ink-500">{error}</p>
    </div>
  {:else if isEmpty}
    <div class="card overflow-hidden">
      <div class="flex items-center gap-2 border-b border-line-soft bg-surface-muted px-4 py-2.5">
        <Icon name="terminal" size={15} class="text-ink-400" />
        <span class="text-[13px] font-medium">开始使用这个仓库</span>
      </div>
      <div class="space-y-4 p-5">
        <p class="text-[13px] leading-relaxed text-ink-500">
          仓库还没有任何提交。在本地初始化并推送第一个提交后，这里会显示文件与 README。
        </p>
        <pre class="overflow-x-auto rounded-lg bg-code p-4 font-mono text-[12px] leading-relaxed text-code-text"><code>git init
git add .
git commit -m "initial commit"
git branch -M {repository.default_branch}
git remote add origin {repository.clone_url}
git push -u origin {repository.default_branch}</code></pre>
        {#if session.user}
          <p class="text-[12.5px] text-ink-400">
            推送凭证使用用户名与
            <a href="/tokens" class="link">访问令牌</a>。
          </p>
        {:else}
          <p class="text-[12.5px] text-ink-400">
            <a href={`/login?next=${encodeURIComponent(projectPath(repository.owner, repository.name, 'code'))}`} class="link">登录</a>
            后即可推送。
          </p>
        {/if}
      </div>
    </div>
  {:else}
    <div class="card overflow-hidden">
      <div class="flex items-center justify-between border-b border-line-soft bg-surface-muted px-4 py-2 text-[11px] font-medium uppercase tracking-wider text-ink-400">
        <span>文件</span>
        <span class="hidden sm:block">大小</span>
      </div>

      {#if loading}
        <div class="divide-y divide-line-faint">
          {#each Array(4) as _, index (index)}
            <div class="flex items-center gap-3 px-4 py-3">
              <div class="h-4 w-4 animate-pulse rounded bg-surface-strong"></div>
              <div class="h-3.5 w-40 animate-pulse rounded bg-surface-strong"></div>
            </div>
          {/each}
        </div>
      {:else}
        <div class="divide-y divide-line-faint">
          {#if path}
            <button
              type="button"
              class="flex w-full items-center gap-3 px-4 py-2.5 text-left transition hover:bg-surface-muted"
              onclick={() => openTree(parentPath)}
            >
              <Icon name="folder" size={16} class="text-ink-400" />
              <span class="font-mono text-[13px] text-ink-500">..</span>
            </button>
          {/if}

          {#each tree?.entries ?? [] as entry (entry.path)}
            <div class="group flex items-center gap-3 px-4 py-2.5 transition hover:bg-surface-muted">
              <Icon
                name={entry.kind === 'tree' ? 'folder' : 'file'}
                size={16}
                class={entry.kind === 'tree' ? 'text-brand-500' : 'text-ink-400'}
              />
              <button
                type="button"
                class="min-w-0 flex-1 truncate text-left text-[13px] text-ink-800 hover:text-brand-700 hover:underline"
                onclick={() => (entry.kind === 'tree' ? openTree(entry.path) : openBlob(entry.path))}
              >
                {entry.name}
              </button>
              <span class="hidden shrink-0 text-[11px] tabular-nums text-ink-400 sm:block">
                {entry.kind === 'blob' ? formatBytes(entry.size) : ''}
              </span>
            </div>
          {/each}

          {#if (tree?.entries ?? []).length === 0}
            <div class="px-4 py-10 text-center text-[13px] text-ink-400">空目录</div>
          {/if}
        </div>
      {/if}
    </div>

    {#if path === '' && readme && !readme.is_binary}
      <section class="card mt-4 overflow-hidden">
        <div class="flex items-center gap-2 border-b border-line-soft bg-surface-muted px-4 py-2.5">
          <Icon name="file" size={14} class="text-ink-400" />
          <a
            href={projectPath(repository.owner, repository.name, 'blob', {
              path: readme.path,
              ref: activeRef,
            })}
            class="text-[12.5px] font-medium text-ink-700 hover:text-brand-700 hover:underline"
          >
            {readme.name}
          </a>
          <span class="ml-auto text-[11px] text-ink-400">{formatBytes(readme.size)}</span>
        </div>
        {#if readme.truncated}
          <div class="border-b border-warning-line bg-warning-soft px-4 py-2 text-[12px] text-warning">
            文件较大，仅渲染前 512 KB。
          </div>
        {/if}
        <div class="markdown-body px-6 py-5">
          {@html renderMarkdown(readme.content)}
        </div>
      </section>
    {/if}
  {/if}
</div>
