<script>
  // 仓库内页外壳：项目头、导航标签与响应式内容分栏。
  import Icon from './Icon.svelte';
  import CloneMenu from './CloneMenu.svelte';
  import ProjectAvatar from './ProjectAvatar.svelte';
  import ProjectInfo from './ProjectInfo.svelte';
  import LatestCommit from './LatestCommit.svelte';
  import BranchSelect from './BranchSelect.svelte';
  import FileSearch from './FileSearch.svelte';
  import { projectPath } from '../lib/router.svelte.js';
  import { session } from '../lib/session.svelte.js';
  let {
    repository,
    view,
    activeRef = '',
    branches = [],
    tags = [],
    contributors = [],
    languages = [],
    latestCommit = null,
    onbranch = () => {},
    onupdated = () => {},
    children,
  } = $props();

  // 是否具备仓库管理权限。
  const canManage = $derived(
    Boolean(
      session.user &&
        (session.user.is_admin || session.user.username === repository.owner),
    ),
  );

  // 代码视图包含目录与文件。
  const activeView = $derived(view === 'tree' || view === 'blob' ? 'code' : view);

  // 详情信息栏只在代码浏览相关视图显示，提交、分支与设置页保持整宽。
  const showInfo = $derived(view === 'code' || view === 'tree' || view === 'blob');

  // 设置页地址。
  const settingsHref = $derived(projectPath(repository.owner, repository.name, 'settings'));

  // 分支列表地址。
  const branchesHref = $derived(projectPath(repository.owner, repository.name, 'branches'));

  // 仓库导航标签。
  const navItems = $derived([
    { key: 'code', label: '代码', href: projectPath(repository.owner, repository.name, 'code') },
    { key: 'commits', label: '提交', href: projectPath(repository.owner, repository.name, 'commits') },
    { key: 'branches', label: '分支', href: projectPath(repository.owner, repository.name, 'branches') },
    {
      key: 'releases',
      label: '发行',
      href: projectPath(repository.owner, repository.name, 'releases'),
    },
    ...(canManage
      ? [{ key: 'settings', label: '设置', href: settingsHref }]
      : []),
  ]);
</script>

<header class="@container px-5 pt-4 sm:px-6">
  <div class="grid gap-x-8 @min-[880px]:grid-cols-[minmax(0,1fr)_288px]">
    <!-- 面包屑：命名空间路径，末段为当前项目。 -->
    <nav
      class="flex min-w-0 items-center gap-1 text-[12.5px] leading-4 @min-[880px]:col-span-2"
      aria-label="面包屑"
    >
      <a href="/" class="shrink-0 text-ink-500 transition-colors hover:text-brand-700">项目</a>
      <Icon name="chevron-right" size={10} class="shrink-0 text-ink-400" />
      <span class="truncate text-ink-500">{repository.owner}</span>
      <Icon name="chevron-right" size={10} class="shrink-0 text-ink-400" />
      <ProjectAvatar {repository} size={16} />
      <span class="truncate font-medium text-ink-800">{repository.name}</span>
    </nav>

    <!-- 标题行：项目标识、名称与可见性。 -->
    <div class="mt-4 flex items-center gap-4">
      <ProjectAvatar {repository} size={56} />

      <div class="flex min-w-0 flex-wrap items-center gap-x-3 gap-y-1">
        <h1 class="truncate text-[26px] font-semibold leading-tight tracking-[-0.01em] text-ink-900">
          {repository.name}
        </h1>
        <Icon
          name={repository.visibility === 'public' ? 'globe' : 'lock'}
          size={16}
          class="shrink-0 text-ink-400"
          title={repository.visibility === 'public' ? '公开项目' : '私有项目'}
        />
      </div>
    </div>

  </div>
</header>

<!-- 小屏幕没有左侧导航，保留横向标签；桌面端由左侧列表承担视图切换。 -->
<nav
  class="flex gap-6 overflow-x-auto border-b border-line-faint px-5 sm:px-6 lg:hidden"
  aria-label="仓库导航"
>
  {#each navItems as item (item.key)}
    <a
      href={item.href}
      class="-mb-px shrink-0 border-b-2 px-0.5 py-3 text-[13.5px] transition-colors
        {activeView === item.key
          ? 'border-brand-500 font-medium text-ink-900'
          : 'border-transparent text-ink-500 hover:text-ink-900'}"
      aria-current={activeView === item.key ? 'page' : undefined}
    >
      {item.label}
    </a>
  {/each}
</nav>

<div class="@container px-5 pb-8 pt-4 sm:px-6">
  {#if showInfo}
    <div class="grid gap-6 @min-[880px]:grid-cols-[minmax(0,1fr)_288px] @min-[880px]:items-start @min-[880px]:gap-8">
      <div class="min-w-0">
        {#if activeView === 'code'}
          <!-- 工具条：分支与统计在左，搜索占满剩余宽度，克隆靠右。 -->
          <div class="mb-3 flex flex-wrap items-center gap-x-3 gap-y-2">
            <div class="flex min-w-0 items-center gap-3">
              <BranchSelect
                {branches}
                {tags}
                value={activeRef}
                onchange={onbranch}
                {branchesHref}
              />

              <a
                href={branchesHref}
                class="flex items-center gap-1 text-[12.5px] text-ink-500 transition-colors hover:text-brand-700"
              >
                <Icon name="branch" size={13} class="text-ink-400" />
                {branches.length} 个分支
              </a>

              {#if tags.length > 0}
                <a
                  href={branchesHref}
                  class="flex items-center gap-1 text-[12.5px] text-ink-500 transition-colors hover:text-brand-700"
                >
                  <Icon name="tag" size={13} class="text-ink-400" />
                  {tags.length} 个标签
                </a>
              {/if}
            </div>

            <div class="min-w-0 flex-1 basis-full sm:basis-0">
              <FileSearch {repository} {activeRef} />
            </div>

            <div class="shrink-0">
              <CloneMenu {repository} />
            </div>
          </div>
        {/if}

        {#if activeView === 'code' && latestCommit}
          <div class="mb-3">
            <LatestCommit {repository} commit={latestCommit} />
          </div>
        {/if}
        {@render children?.()}
      </div>
      <ProjectInfo
        {repository}
        {canManage}
        {contributors}
        {languages}
        {onupdated}
      />
    </div>
  {:else}
    {@render children?.()}
  {/if}
</div>
