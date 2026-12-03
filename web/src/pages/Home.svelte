<script>
  // 首页：项目列表、搜索与新建入口。
  import Icon from '../components/Icon.svelte';
  import RepoCard from '../components/RepoCard.svelte';
  import EmptyState from '../components/EmptyState.svelte';
  import { api } from '../lib/api.js';
  import { session } from '../lib/session.svelte.js';

  let repos = $state([]);
  let loading = $state(true);
  let error = $state('');
  let keyword = $state('');

  // 关键字过滤，匹配仓库名、描述与所有者。
  const filtered = $derived.by(() => {
    const term = keyword.trim().toLowerCase();
    if (!term) return repos;
    return repos.filter((repo) =>
      [repo.name, repo.description, repo.owner].some((field) =>
        (field || '').toLowerCase().includes(term),
      ),
    );
  });

  $effect(() => {
    // 登录状态变化会影响可见仓库范围。
    const userId = session.user?.id ?? null;
    const controller = new AbortController();
    loading = true;
    error = '';

    api
      .listRepos(controller.signal)
      .then((data) => {
        repos = data;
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

<main class="mx-auto max-w-[1200px] px-4 py-8 sm:px-6">
  <div class="rise">
    <div class="flex flex-wrap items-end justify-between gap-4">
      <div>
        <h1 class="text-[22px] font-semibold tracking-tight">项目</h1>
        <p class="mt-1 text-[13px] text-ink-500">
          {#if loading}
            正在加载…
          {:else}
            {repos.length} 个可见项目
          {/if}
        </p>
      </div>

      <div class="flex items-center gap-2">
        {#if repos.length > 3}
          <div class="relative hidden sm:block">
            <Icon name="search" size={14} class="pointer-events-none absolute left-2.5 top-1/2 -translate-y-1/2 text-ink-400" />
            <input
              class="input h-9 w-52 pl-8"
              placeholder="筛选项目"
              bind:value={keyword}
              aria-label="筛选项目"
            />
          </div>
        {/if}
        {#if session.user}
          <a href="/new" class="btn btn-primary">
            <Icon name="plus" size={15} />
            新建项目
          </a>
        {/if}
      </div>
    </div>

    {#if !session.user && !session.loading}
      <div class="mt-5 flex flex-wrap items-center gap-3 rounded-xl border border-brand-100 bg-brand-50 px-4 py-3">
        <Icon name="user" size={16} class="text-brand-600" />
        <p class="text-[13px] text-ink-600">登录后可以创建项目并推送代码。</p>
        <div class="ml-auto flex gap-2">
          <a href="/login" class="btn btn-secondary btn-sm">登录</a>
          <a href="/register" class="btn btn-primary btn-sm">注册</a>
        </div>
      </div>
    {/if}

    <div class="mt-6">
      {#if error}
        <div class="card px-5 py-10 text-center">
          <p class="text-[14px] font-medium">无法加载项目</p>
          <p class="mt-1 text-[13px] text-ink-500">{error}</p>
        </div>
      {:else if loading}
        <div class="grid gap-3 sm:grid-cols-2">
          {#each Array(4) as _, index (index)}
            <div class="card h-[132px] animate-pulse bg-surface p-4">
              <div class="flex gap-3">
                <div class="h-9 w-9 rounded-lg bg-surface-strong"></div>
                <div class="flex-1 space-y-2.5">
                  <div class="h-3.5 w-1/3 rounded bg-surface-strong"></div>
                  <div class="h-3 w-2/3 rounded bg-surface-inset"></div>
                  <div class="h-3 w-1/2 rounded bg-surface-inset"></div>
                </div>
              </div>
            </div>
          {/each}
        </div>
      {:else if filtered.length === 0 && keyword}
        <EmptyState icon="search" title="没有匹配的项目" description="换一个关键字试试。" />
      {:else if repos.length === 0}
        <EmptyState
          icon="folder"
          title={session.user ? '还没有项目' : '暂无公开项目'}
          description={session.user ? '创建一个项目，然后用 Git 推送你的代码。' : '登录后可以创建自己的项目。'}
        >
          {#if session.user}
            <a href="/new" class="btn btn-primary">
              <Icon name="plus" size={15} />
              新建项目
            </a>
          {/if}
        </EmptyState>
      {:else}
        <div class="grid gap-3 sm:grid-cols-2">
          {#each filtered as repository (repository.id)}
            <RepoCard {repository} />
          {/each}
        </div>
      {/if}
    </div>
  </div>
</main>
