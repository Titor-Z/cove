<script>
  // 首页：项目列表、搜索与新建入口。
  import Icon from '../components/Icon.svelte';
  import PageHeader from '../components/PageHeader.svelte';
  import RepoCard from '../components/RepoCard.svelte';
  import EmptyState from '../components/EmptyState.svelte';
  import { api } from '../lib/api.js';
  import { session } from '../lib/session.svelte.js';
  import { queryOf, router } from '../lib/router.svelte.js';

  let repos = $state([]);
  let loading = $state(true);
  let error = $state('');
  let keyword = $state(queryOf().q || '');
  let lastQuery = keyword;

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

  // 顶栏搜索跳转后同步关键字。
  $effect(() => {
    const next = queryOf(router.path).q || '';
    if (next !== lastQuery) {
      keyword = next;
      lastQuery = next;
    }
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

<PageHeader
  title="项目"
  description={loading ? '正在加载…' : `${repos.length} 个可见项目`}
>
  {#snippet actions()}
    {#if repos.length > 3}
      <div class="relative hidden sm:block">
        <Icon
          name="search"
          size={14}
          class="pointer-events-none absolute left-2.5 top-1/2 -translate-y-1/2 text-ink-400"
        />
        <input
          class="h-8 w-56 rounded-md border border-line-strong bg-surface pl-8 pr-2.5 text-[13px] outline-none transition placeholder:text-ink-400 focus:border-brand-500 focus:ring-2 focus:ring-brand-500/15"
          placeholder="筛选项目"
          bind:value={keyword}
          aria-label="筛选项目"
        />
      </div>
    {/if}
    {#if session.user}
      <a href="/new" class="btn btn-primary">
        <Icon name="plus" size={14} />
        新建项目
      </a>
    {/if}
  {/snippet}
</PageHeader>

<div class="px-5 py-5 sm:px-7">
  {#if !session.user && !session.loading}
    <div
      class="mb-4 flex flex-wrap items-center gap-3 rounded-lg border border-brand-100 bg-brand-50 px-4 py-3"
    >
      <Icon name="user" size={16} class="text-brand-600" />
      <p class="text-[13px] text-ink-600">登录后可以创建项目并推送代码。</p>
      <div class="ml-auto flex gap-2">
        <a href="/login" class="btn btn-secondary btn-sm">登录</a>
        <a href="/register" class="btn btn-primary btn-sm">注册</a>
      </div>
    </div>
  {/if}

  {#if error}
    <div class="rounded-lg border border-line-soft px-5 py-10 text-center">
      <p class="text-[14px] font-medium">无法加载项目</p>
      <p class="mt-1 text-[13px] text-ink-500">{error}</p>
    </div>
  {:else if loading}
    <div class="overflow-hidden rounded-lg border border-line-soft">
      {#each Array(4) as _, index (index)}
        <div class="flex items-center gap-3 border-b border-line-faint px-4 py-4 last:border-0">
          <div class="h-8 w-8 animate-pulse rounded-md bg-surface-strong"></div>
          <div class="flex-1 space-y-2">
            <div class="h-3.5 w-40 animate-pulse rounded bg-surface-strong"></div>
            <div class="h-3 w-64 animate-pulse rounded bg-surface-inset"></div>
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
          <Icon name="plus" size={14} />
          新建项目
        </a>
      {/if}
    </EmptyState>
  {:else}
    <div class="overflow-hidden rounded-lg border border-line-soft">
      <div
        class="hidden grid-cols-[minmax(0,1fr)_140px_130px] items-center gap-4 border-b border-line-soft bg-surface-muted px-4 py-2 text-[11px] font-semibold uppercase tracking-wider text-ink-500 sm:grid"
      >
        <span>项目</span>
        <span>可见性</span>
        <span class="text-right">最近更新</span>
      </div>
      {#each filtered as repository (repository.id)}
        <RepoCard {repository} />
      {/each}
    </div>
  {/if}
</div>
