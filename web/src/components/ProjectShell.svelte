<script>
  // 仓库内页外壳：左侧项目信息与导航，右侧内容区。
  import Icon from './Icon.svelte';
  import CopyButton from './CopyButton.svelte';
  import { projectPath } from '../lib/router.svelte.js';
  import { session } from '../lib/session.svelte.js';

  let { repository, view, children } = $props();

  // 是否具备仓库管理权限。
  const canManage = $derived(
    Boolean(
      session.user &&
        (session.user.is_admin || session.user.username === repository.owner),
    ),
  );

  // 侧边导航项。
  const navItems = $derived([
    {
      key: 'code',
      label: '代码',
      icon: 'code',
      href: projectPath(repository.owner, repository.name, 'code'),
    },
    {
      key: 'commits',
      label: '提交',
      icon: 'commit',
      href: projectPath(repository.owner, repository.name, 'commits', {
        ref: repository.default_branch,
      }),
    },
    {
      key: 'branches',
      label: '分支',
      icon: 'branch',
      href: projectPath(repository.owner, repository.name, 'branches'),
    },
    ...(canManage
      ? [
          {
            key: 'settings',
            label: '设置',
            icon: 'settings',
            href: projectPath(repository.owner, repository.name, 'settings'),
          },
        ]
      : []),
  ]);
</script>

<div class="mx-auto max-w-[1400px] px-4 py-6 sm:px-6">
  <div class="flex flex-col gap-5 lg:flex-row lg:items-start lg:gap-7">
    <aside class="w-full shrink-0 lg:sticky lg:top-20 lg:w-[264px]">
      <div class="card p-4">
        <div class="flex items-start gap-3">
          <span
            class="grid h-10 w-10 shrink-0 place-items-center rounded-lg bg-gradient-to-br from-brand-500 to-brand-600 text-[17px] font-black text-white shadow-sm"
          >
            {(repository.name || '?').slice(0, 1).toUpperCase()}
          </span>
          <div class="min-w-0">
            <a
              href={projectPath(repository.owner, repository.name, 'code')}
              class="block truncate text-[15px] font-semibold leading-6 hover:text-brand-700"
            >
              {repository.name}
            </a>
            <p class="truncate text-[12px] text-ink-400">{repository.owner}</p>
          </div>
        </div>

        {#if repository.description}
          <p class="mt-3 line-clamp-3 text-[12.5px] leading-relaxed text-ink-500">
            {repository.description}
          </p>
        {/if}

        <div class="mt-3 flex flex-wrap items-center gap-1.5">
          <span class="badge">
            <Icon name={repository.visibility === 'public' ? 'globe' : 'lock'} size={10} />
            {repository.visibility === 'public' ? '公开' : '私有'}
          </span>
          <span class="badge">
            <Icon name="branch" size={10} />
            {repository.default_branch}
          </span>
        </div>
      </div>

      <nav class="card mt-3 flex gap-1 overflow-x-auto p-1.5 lg:block">
        {#each navItems as item (item.key)}
          <a
            href={item.href}
            class="flex shrink-0 items-center gap-2.5 rounded-md px-3 py-2 text-[13px] transition lg:mb-0.5
              {view === item.key
                ? 'bg-brand-50 font-medium text-brand-700'
                : 'text-ink-500 hover:bg-surface-hover hover:text-ink-900'}"
            aria-current={view === item.key ? 'page' : undefined}
          >
            <Icon name={item.icon} size={15} />
            {item.label}
          </a>
        {/each}
      </nav>

      <div class="mt-3 hidden lg:block">
        <div class="mb-1.5 flex items-center justify-between px-0.5">
          <span class="text-[11px] font-semibold uppercase tracking-wider text-ink-400">Clone</span>
          <CopyButton value={repository.clone_url} label="复制" compact />
        </div>
        <code
          class="block truncate rounded-lg border border-line bg-surface px-3 py-2 font-mono text-[11px] text-ink-500"
          title={repository.clone_url}
        >
          {repository.clone_url}
        </code>
      </div>
    </aside>

    <main class="min-w-0 flex-1">
      <div class="mb-4 flex items-center gap-1.5 text-[12.5px] text-ink-400">
        <a href="/" class="transition hover:text-ink-700">项目</a>
        <Icon name="chevron-right" size={11} />
        <span>{repository.owner}</span>
        <Icon name="chevron-right" size={11} />
        <a
          href={projectPath(repository.owner, repository.name, 'code')}
          class="transition hover:text-ink-700"
        >
          {repository.name}
        </a>
      </div>

      {@render children?.()}
    </main>
  </div>
</div>
