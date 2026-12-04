<script>
  // 左侧上下文导航：普通页面显示全局入口，仓库页显示仓库导航，并支持底部收起。
  import Icon from './Icon.svelte';
  import ProjectAvatar from './ProjectAvatar.svelte';
  import { session } from '../lib/session.svelte.js';
  import { meta } from '../lib/meta.svelte.js';
  import { projectContext } from '../lib/project-context.svelte.js';
  import { toggleSidebar } from '../lib/ui.svelte.js';
  import { projectPath } from '../lib/router.svelte.js';

  let { route, compact = false, toggle = true } = $props();

  // 当前是否位于仓库页。
  const inProject = $derived(route.name === 'project');

  // 仓库导航的选中项。
  const projectView = $derived(route.view === 'tree' || route.view === 'blob' ? 'code' : route.view);

  // 仓库导航地址。
  function repoHref(view) {
    const repository = projectContext.repository;
    if (!repository) return '/';
    return projectPath(repository.owner, repository.name, view);
  }

  // 仓库导航项。
  const projectItems = $derived([
    { key: 'code', label: '代码', icon: 'code', href: repoHref('code') },
    { key: 'commits', label: '提交', icon: 'commit', href: repoHref('commits') },
    { key: 'branches', label: '分支', icon: 'branch', href: repoHref('branches') },
    { key: 'releases', label: '发行', icon: 'rocket', href: repoHref('releases') },
    ...(projectContext.canManage
      ? [{ key: 'settings', label: '设置', icon: 'settings', href: repoHref('settings') }]
      : []),
  ]);

  // 全局导航分组。
  const globalGroups = $derived([
    {
      label: '工作台',
      items: [{ key: 'home', label: '项目', icon: 'folder', href: '/', active: route.name === 'home' }],
    },
    ...(session.user
      ? [
          {
            label: '账户',
            items: [
              {
                key: 'profile',
                label: '个人资料',
                icon: 'user',
                href: '/profile',
                active: route.name === 'profile',
              },
              {
                key: 'tokens',
                label: '令牌',
                icon: 'key',
                href: '/tokens',
                active: route.name === 'tokens',
              },
            ],
          },
        ]
      : []),
    ...(session.user?.is_admin
      ? [
          {
            label: '实例',
            items: [
              {
                key: 'admin',
                label: '管理后台',
                icon: 'shield',
                href: '/admin',
                active: route.name === 'admin',
              },
            ],
          },
        ]
      : []),
  ]);

  // 导航项样式。
  function linkClass(active) {
    return compact
      ? `grid h-9 w-9 place-items-center rounded-md ${active ? 'bg-surface text-brand-700 shadow-panel' : 'text-ink-500 transition hover:bg-surface/60 hover:text-ink-900'}`
      : `flex h-8 items-center gap-2.5 rounded-md px-2.5 text-[13px] ${active ? 'bg-surface font-medium text-brand-700 shadow-panel' : 'text-ink-600 transition hover:bg-surface/60 hover:text-ink-900'}`;
  }

  // 分组分隔，收起时用短横线代替文字标签。
  const groupLabelClass = 'px-2.5 pb-2 text-[11px] font-semibold uppercase tracking-wider text-ink-400';
</script>

<div class="flex h-full flex-col pb-4 pt-2 {compact ? 'px-2' : 'px-3'}">
  <div class="min-h-0 flex-1 overflow-y-auto {compact ? 'overflow-x-hidden [scrollbar-width:none]' : ''}">
    {#if inProject && projectContext.repository}
      <a
        href="/"
        class="mb-3 flex h-9 items-center rounded-md text-ink-500 transition hover:bg-surface/60 hover:text-ink-900 {compact
          ? 'w-9 justify-center'
          : 'gap-1.5 px-2.5 text-[12.5px]'}"
        title="所有项目"
      >
        <Icon name="chevron-left" size={13} />
        {#if !compact}<span>所有项目</span>{/if}
      </a>

      <div class="flex items-center pb-4 {compact ? 'justify-center' : 'gap-2.5 px-2'}">
        <ProjectAvatar repository={projectContext.repository} size={36} />
        {#if !compact}
          <div class="min-w-0">
            <p class="truncate text-[13.5px] font-semibold leading-4">
              {projectContext.repository.name}
            </p>
            <p class="mt-0.5 truncate text-[11.5px] leading-4 text-ink-500">
              {projectContext.repository.owner}
            </p>
          </div>
        {/if}
      </div>

      {#if compact}
        <div class="mx-auto my-2 h-px w-6 bg-line"></div>
      {:else}
        <p class={groupLabelClass}>仓库</p>
      {/if}

      <nav class="space-y-0.5 {compact ? 'flex flex-col items-center' : ''}" aria-label="仓库导航">
        {#each projectItems as item (item.key)}
          <a
            href={item.href}
            class={linkClass(projectView === item.key)}
            title={item.label}
            aria-label={item.label}
            aria-current={projectView === item.key ? 'page' : undefined}
          >
            <Icon
              name={item.icon}
              size={16}
              class={projectView === item.key ? 'text-brand-600' : 'text-ink-400'}
            />
            {#if !compact}<span>{item.label}</span>{/if}
          </a>
        {/each}
      </nav>
    {:else}
      {#each globalGroups as group (group.label)}
        <div class="mb-6 last:mb-0">
          {#if compact}
            <div class="mx-auto mb-3 h-px w-6 bg-line"></div>
          {:else}
            <p class={groupLabelClass}>{group.label}</p>
          {/if}

          <nav class="space-y-0.5 {compact ? 'flex flex-col items-center' : ''}" aria-label={group.label}>
            {#each group.items as item (item.key)}
              <a
                href={item.href}
                class={linkClass(item.active)}
                title={item.label}
                aria-label={item.label}
                aria-current={item.active ? 'page' : undefined}
              >
                <Icon
                  name={item.icon}
                  size={16}
                  class={item.active ? 'text-brand-600' : 'text-ink-400'}
                />
                {#if !compact}<span>{item.label}</span>{/if}
              </a>
            {/each}
          </nav>
        </div>
      {/each}
    {/if}
  </div>

  <div class="shrink-0 pt-4">
    {#if !inProject && !compact}
      <div class="flex items-center justify-between px-0.5 pb-2 text-[11px] text-ink-400">
        <span class="font-mono">forge {meta.version || ''}</span>
        {#if meta.sshEnabled}
          <span class="flex items-center gap-1">
            <span class="h-1.5 w-1.5 rounded-full bg-success"></span>
            SSH
          </span>
        {/if}
      </div>
    {/if}

    {#if toggle}
      <div class="border-t border-line-soft pt-2">
        <button
          type="button"
          class="flex h-8 w-full items-center rounded-md text-ink-500 transition hover:bg-surface/60 hover:text-ink-900 {compact
            ? 'justify-center'
            : 'gap-2.5 px-2.5 text-[12px]'}"
          onclick={toggleSidebar}
          title={compact ? '展开侧边栏' : '收起侧边栏'}
          aria-label={compact ? '展开侧边栏' : '收起侧边栏'}
          aria-expanded={!compact}
        >
          <Icon name={compact ? 'chevron-right' : 'chevron-left'} size={14} />
          {#if !compact}<span>收起侧边栏</span>{/if}
        </button>
      </div>
    {/if}
  </div>
</div>
