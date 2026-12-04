<script>
  // 仓库页面：加载仓库元数据，按子视图渲染内容。
  import ProjectShell from '../components/ProjectShell.svelte';
  import CodeBrowser from '../components/CodeBrowser.svelte';
  import DiffView from '../components/DiffView.svelte';
  import FileViewer from '../components/FileViewer.svelte';
  import CommitList from '../components/CommitList.svelte';
  import BranchList from '../components/BranchList.svelte';
  import Releases from './Releases.svelte';
  import SettingsPanel from '../components/SettingsPanel.svelte';
  import Icon from '../components/Icon.svelte';
  import { onDestroy } from 'svelte';
  import { api } from '../lib/api.js';
  import { session } from '../lib/session.svelte.js';
  import { resetProjectContext, updateProjectContext } from '../lib/project-context.svelte.js';
  import { navigate, projectPath, replace } from '../lib/router.svelte.js';

  let {
    owner,
    repo,
    view,
    path = '',
    ref = '',
    tag = '',
    from = '',
    to = '',
    mergeBase = false,
  } = $props();

  let repository = $state(null);
  let loading = $state(true);
  let error = $state('');
  let status = $state(0);
  let branches = $state([]);
  let tags = $state([]);
  let contributors = $state([]);
  let languages = $state([]);
  let latestCommit = $state(null);

  // 当前分支：URL 未指定时回退到默认分支，供页头工具条与代码浏览共用。
  const activeRef = $derived(
    ref || branches.find((branch) => branch.is_default)?.name || repository?.default_branch || '',
  );

  /// 切换分支并保留当前路径。
  function switchBranch(branch) {
    const target = path ? 'tree' : 'code';
    navigate(projectPath(owner, repo, target, { path, ref: branch }));
  }

  // 是否具备管理权限。
  const canManage = $derived(
    Boolean(
      session.user &&
        repository &&
        (session.user.is_admin || session.user.username === repository.owner),
    ),
  );

  // 把仓库详情同步给左侧导航，避免侧栏重复请求。
  $effect(() => {
    updateProjectContext(repository, canManage);
  });

  onDestroy(resetProjectContext);

  $effect(() => {
    // 仓库标识变化时重新加载详情。
    const ownerName = owner;
    const repoName = repo;
    const controller = new AbortController();
    loading = true;
    error = '';
    repository = null;

    api
      .getRepo(ownerName, repoName, controller.signal)
      .then((data) => {
        repository = data;
        loading = false;
        // 旧仓库名回落命中时，把地址栏换回当前名称。
        if (data.name !== repoName) {
          replace(projectPath(data.owner, data.name, view, { path, ref, tag }));
        }
      })
      .catch((cause) => {
        if (cause.name === 'AbortError') return;
        status = cause.status || 0;
        error = cause.message;
        loading = false;
      });

    return () => controller.abort();
  });

  $effect(() => {
    // 仓库加载后取一次分支列表，供页头切换与代码浏览共用。
    const current = repository;
    if (!current) return;
    const controller = new AbortController();
    branches = [];

    api
      .branches(current.owner, current.name, controller.signal)
      .then((data) => (branches = data))
      .catch((cause) => {
        if (cause.name !== 'AbortError') branches = [];
      });

    return () => controller.abort();
  });

  $effect(() => {
    // 仓库加载后取一次标签列表，供工具条统计与分支页使用。
    const current = repository;
    if (!current) return;
    const controller = new AbortController();
    tags = [];

    api
      .tags(current.owner, current.name, controller.signal)
      .then((data) => (tags = data))
      .catch((cause) => {
        if (cause.name !== 'AbortError') tags = [];
      });

    return () => controller.abort();
  });

  $effect(() => {
    // 仓库包与当前引用变化时刷新贡献者与语言占比。
    const current = repository;
    const revision = activeRef;
    if (!current) return;
    const controller = new AbortController();
    contributors = [];
    languages = [];

    api
      .contributors(current.owner, current.name, { ref: revision }, controller.signal)
      .then((data) => (contributors = data))
      .catch((cause) => {
        if (cause.name !== 'AbortError') contributors = [];
      });

    api
      .languages(current.owner, current.name, { ref: revision }, controller.signal)
      .then((data) => (languages = data))
      .catch((cause) => {
        if (cause.name !== 'AbortError') languages = [];
      });

    return () => controller.abort();
  });

  $effect(() => {
    // 当前分支的最新提交，供提交摘要条使用。
    const current = repository;
    const revision = activeRef;
    if (!current || !revision) return;
    const controller = new AbortController();
    latestCommit = null;

    api
      .commits(current.owner, current.name, { ref: revision, limit: 1 }, controller.signal)
      .then((data) => (latestCommit = data[0] ?? null))
      .catch((cause) => {
        if (cause.name !== 'AbortError') latestCommit = null;
      });

    return () => controller.abort();
  });
</script>

{#if loading}
  <div class="px-5 py-16 sm:px-7">
    <div class="mx-auto max-w-md space-y-3 text-center">
      <div class="mx-auto h-10 w-10 animate-pulse rounded-lg bg-surface-strong"></div>
      <div class="mx-auto h-3.5 w-40 animate-pulse rounded bg-surface-strong"></div>
      <div class="mx-auto h-3 w-56 animate-pulse rounded bg-surface-inset"></div>
    </div>
  </div>
{:else if error}
  <main class="mx-auto max-w-[520px] px-5 py-20 text-center sm:px-7">
    <span class="mx-auto mb-4 grid h-12 w-12 place-items-center rounded-full bg-surface-soft text-ink-400">
      <Icon name={status === 403 ? 'lock' : 'search'} size={22} />
    </span>
    <h1 class="text-[18px] font-semibold">
      {status === 403 ? '没有访问权限' : '仓库不存在'}
    </h1>
    <p class="mt-1.5 text-[13px] text-ink-500">{error}</p>
    <a href="/" class="btn btn-secondary mt-5">返回项目列表</a>
  </main>
{:else}
  <ProjectShell
    {repository}
    {view}
    {activeRef}
    {branches}
    {tags}
    {contributors}
    {languages}
    {latestCommit}
    onbranch={switchBranch}
    onupdated={(updated) => (repository = updated)}
  >
    {#if view === 'blob'}
      <FileViewer {repository} {ref} {path} />
    {:else if view === 'commits'}
      <CommitList {repository} {ref} />
    {:else if view === 'commit'}
      <DiffView {repository} mode="commit" revision={path} />
    {:else if view === 'compare'}
      <DiffView {repository} mode="compare" {from} {to} {mergeBase} />
    {:else if view === 'branches'}
      <BranchList {repository} {tags} />
    {:else if view === 'releases'}
      <Releases {repository} {canManage} {tag} />
    {:else if view === 'settings'}
      {#if canManage}
        <SettingsPanel {repository} onupdated={(updated) => (repository = updated)} />
      {:else}
        <div class="card px-5 py-12 text-center">
          <p class="text-[14px] font-medium">没有管理权限</p>
          <p class="mt-1 text-[13px] text-ink-500">只有仓库所有者可以修改设置。</p>
        </div>
      {/if}
    {:else}
      <CodeBrowser {repository} {path} {activeRef} {branches} />
    {/if}
  </ProjectShell>
{/if}
