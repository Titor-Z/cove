<script>
  // 项目信息栏：GitHub 式「关于」卡片，描述、主页、主题、统计、贡献者与语言。
  import Icon from './Icon.svelte';
  import RepoEditDialog from './RepoEditDialog.svelte';
  import { api } from '../lib/api.js';
  import { projectPath } from '../lib/router.svelte.js';
  import { absoluteTime, formatBytes, relativeTime } from '../lib/format.js';

  let {
    repository,
    canManage = false,
    contributors = [],
    languages = [],
    onupdated = () => {},
  } = $props();

  // 详情编辑弹窗开关。
  let editOpen = $state(false);

  // 最新发行，没有发行时保持为空。
  let latestRelease = $state(null);

  $effect(() => {
    // 仓库变化时读取最新发行，失败不影响信息栏其余部分。
    const owner = repository.owner;
    const name = repository.name;
    const controller = new AbortController();
    latestRelease = null;

    api
      .releases(owner, name, controller.signal)
      .then((list) => (latestRelease = list.find((item) => !item.is_draft) ?? null))
      .catch(() => {});

    return () => controller.abort();
  });

  // 贡献者头像底色，按邮箱散列固定取值，保证同一作者颜色稳定。
  const avatarColors = [
    'bg-brand-100 text-brand-700',
    'bg-success-soft text-success',
    'bg-warning-soft text-warning',
    'bg-surface-strong text-ink-700',
    'bg-danger-soft text-danger',
  ];

  // 语言占比条配色，与图例共用。
  const languageColors = ['bg-brand-500', 'bg-success', 'bg-warning', 'bg-danger', 'bg-ink-400'];

  // 最近活动时间优先使用推送时间。
  const updatedAt = $derived(repository.pushed_at || repository.updated_at);

  // 统计行：图标、文案与提示。
  const stats = $derived([
    {
      key: 'updated',
      icon: 'clock',
      label: `最近更新 ${relativeTime(updatedAt)}`,
      title: absoluteTime(updatedAt),
    },
    {
      key: 'created',
      icon: 'history',
      label: `创建于 ${relativeTime(repository.created_at)}`,
      title: absoluteTime(repository.created_at),
    },
  ]);

  // 语言总字节数，用于计算占比。
  const languageTotal = $derived(languages.reduce((sum, item) => sum + item.bytes, 0));

  /// 作者名首字母，用作头像占位。
  function initial(name) {
    return (name || '?').trim().charAt(0).toUpperCase();
  }

  /// 按邮箱散列选取头像配色。
  function avatarColor(email) {
    let hash = 0;
    for (const char of email || '') hash = (hash * 31 + char.charCodeAt(0)) % 997;
    return avatarColors[hash % avatarColors.length];
  }

  /// 计算语言占比，保留一位小数。
  function percent(bytes) {
    if (!languageTotal) return '0.0';
    return ((bytes / languageTotal) * 100).toFixed(1);
  }
</script>

<aside
  class="order-first min-w-0 space-y-4 @min-[880px]:order-none @min-[880px]:sticky @min-[880px]:top-4 @min-[880px]:max-h-[calc(100vh-5rem)] @min-[880px]:overflow-y-auto"
  aria-label="关于"
>
  <div class="space-y-3">
    <div class="flex items-center justify-between">
      <h2 class="text-[13px] font-semibold text-ink-900">关于</h2>
      {#if canManage}
        <button
          type="button"
          class="text-ink-400 transition-colors hover:text-brand-700"
          title="编辑项目详情"
          aria-label="编辑项目详情"
          onclick={() => (editOpen = true)}
        >
          <Icon name="settings" size={14} />
        </button>
      {/if}
    </div>

    <p class="text-[13px] leading-relaxed {repository.description ? 'text-ink-700' : 'text-ink-400'}">
      {repository.description || '暂无描述'}
    </p>

    {#if repository.website}
      <a
        href={repository.website}
        target="_blank"
        rel="noreferrer"
        class="flex items-center gap-1.5 text-[12.5px] text-brand-700 transition-colors hover:text-brand-600"
      >
        <Icon name="link" size={13} class="shrink-0" />
        <span class="truncate">{repository.website.replace(/^https?:\/\//, '')}</span>
      </a>
    {/if}

    {#if repository.topics?.length}
      <ul class="flex flex-wrap gap-1.5">
        {#each repository.topics as topic (topic)}
          <li class="rounded-full bg-brand-50 px-2 py-0.5 text-[11.5px] font-medium text-brand-700">
            {topic}
          </li>
        {/each}
      </ul>
    {/if}

    {#if latestRelease}
      <a
        href={projectPath(repository.owner, repository.name, 'releases', {
          tag: latestRelease.tag_name,
        })}
        class="flex items-center gap-2 rounded-md border border-line-soft px-2.5 py-2 text-[12.5px] transition-colors hover:border-brand-300 hover:text-brand-700"
      >
        <Icon name="rocket" size={14} class="shrink-0 text-ink-400" />
        <span class="min-w-0 truncate font-medium">{latestRelease.name}</span>
        <span class="ml-auto shrink-0 font-mono text-[11.5px] text-ink-400">
          {latestRelease.tag_name}
        </span>
      </a>
    {/if}

    <ul class="space-y-1.5 pt-1 text-[12.5px]">
      {#each stats as stat (stat.key)}
        <li>
          <span class="flex items-center gap-2 text-ink-600" title={stat.title}>
            <Icon name={stat.icon} size={14} class="shrink-0 text-ink-400" />
            <span class="truncate">{stat.label}</span>
          </span>
        </li>
      {/each}
    </ul>
  </div>

  {#if contributors.length > 0}
    <div class="space-y-2 border-t border-line-faint pt-3">
      <p class="text-[12.5px] font-semibold text-ink-900">
        贡献者 <span class="font-normal text-ink-400">{contributors.length}</span>
      </p>
      <ul class="flex flex-wrap gap-1.5">
        {#each contributors as person (person.email || person.name)}
          <li
            class="grid h-7 w-7 place-items-center rounded-full text-[11px] font-semibold {avatarColor(
              person.email,
            )}"
            title={`${person.name} · ${person.commits} 次提交`}
          >
            {initial(person.name)}
          </li>
        {/each}
      </ul>
    </div>
  {/if}

  {#if languages.length > 0}
    <div class="space-y-2 border-t border-line-faint pt-3">
      <p class="text-[12.5px] font-semibold text-ink-900">语言</p>
      <div class="flex h-2 overflow-hidden rounded-full bg-surface-inset">
        {#each languages as language, index (language.name)}
          <span
            class="h-full {languageColors[index % languageColors.length]}"
            style="width: {((language.bytes / languageTotal) * 100).toFixed(2)}%"
            title={`${language.name} ${percent(language.bytes)}%`}
          ></span>
        {/each}
      </div>
      <ul class="flex flex-wrap gap-x-3 gap-y-1 text-[11.5px] text-ink-600">
        {#each languages as language, index (language.name)}
          <li class="flex items-center gap-1.5" title={formatBytes(language.bytes)}>
            <span class="h-2 w-2 rounded-full {languageColors[index % languageColors.length]}"></span>
            <span class="font-medium">{language.name}</span>
            <span class="text-ink-400">{percent(language.bytes)}%</span>
          </li>
        {/each}
      </ul>
    </div>
  {/if}
</aside>

  {#if canManage}
    <RepoEditDialog
      open={editOpen}
      {repository}
      onclose={() => (editOpen = false)}
      {onupdated}
    />
  {/if}

