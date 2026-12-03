<script>
  // 仓库页面：加载仓库元数据，按子视图渲染内容。
  import ProjectShell from '../components/ProjectShell.svelte';
  import CodeBrowser from '../components/CodeBrowser.svelte';
  import FileViewer from '../components/FileViewer.svelte';
  import CommitList from '../components/CommitList.svelte';
  import BranchList from '../components/BranchList.svelte';
  import SettingsPanel from '../components/SettingsPanel.svelte';
  import Icon from '../components/Icon.svelte';
  import { api } from '../lib/api.js';
  import { session } from '../lib/session.svelte.js';

  let { owner, repo, view, path = '', ref = '' } = $props();

  let repository = $state(null);
  let loading = $state(true);
  let error = $state('');
  let status = $state(0);

  // 是否具备管理权限。
  const canManage = $derived(
    Boolean(
      session.user &&
        repository &&
        (session.user.is_admin || session.user.username === repository.owner),
    ),
  );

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
      })
      .catch((cause) => {
        if (cause.name === 'AbortError') return;
        status = cause.status || 0;
        error = cause.message;
        loading = false;
      });

    return () => controller.abort();
  });
</script>

{#if loading}
  <div class="mx-auto max-w-[1200px] px-4 py-16 sm:px-6">
    <div class="mx-auto max-w-md space-y-3 text-center">
      <div class="mx-auto h-10 w-10 animate-pulse rounded-lg bg-surface-strong"></div>
      <div class="mx-auto h-3.5 w-40 animate-pulse rounded bg-surface-strong"></div>
      <div class="mx-auto h-3 w-56 animate-pulse rounded bg-surface-inset"></div>
    </div>
  </div>
{:else if error}
  <main class="mx-auto max-w-[520px] px-4 py-20 text-center">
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
  <ProjectShell {repository} {view}>
    {#if view === 'blob'}
      <FileViewer {repository} {ref} {path} />
    {:else if view === 'commits'}
      <CommitList {repository} {ref} />
    {:else if view === 'branches'}
      <BranchList {repository} />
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
      <CodeBrowser {repository} {ref} {path} />
    {/if}
  </ProjectShell>
{/if}
