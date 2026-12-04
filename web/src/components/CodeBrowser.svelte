<script>
  // 代码浏览：分支切换、目录表格、README 渲染。
  import Icon from './Icon.svelte';
  import { api } from '../lib/api.js';
  import { projectPath, navigate } from '../lib/router.svelte.js';
  import { session } from '../lib/session.svelte.js';
  import { formatBytes, relativeTime } from '../lib/format.js';
  import { renderMarkdownDoc } from '../lib/markdown.js';

  let { repository, path = '', activeRef = '', branches = [] } = $props();

  let tree = $state(null);
  let readme = $state(null);
  let loading = $state(true);
  let error = $state('');

  // 文档区页签：readme 或 license。
  let docTab = $state('readme');
  let license = $state(null);
  let licenseLoading = $state(false);
  let licenseError = $state('');
  // 从许可证正文识别出的协议名，供页签标题使用。
  let licenseName = $state('');
  // 目录浮层开关。
  let tocOpen = $state(false);

  // 根目录许可证文件，兼容 LICENSE / LICENCE / COPYING 及常见扩展名。
  const licenseEntry = $derived(
    (tree?.entries ?? []).find(
      (entry) => entry.kind === 'blob' && /^(licen[cs]e|copying)(\.[a-z0-9]+)?$/i.test(entry.name),
    ) ?? null,
  );

  // README 正文与标题目录由同一次渲染产生，保证锚点一致。
  let doc = $state({ html: '', headings: [] });

  $effect(() => {
    // README 内容变化时按需加载解析库并渲染。
    const source = readme && !readme.is_binary ? readme.content : null;
    doc = { html: '', headings: [] };
    if (source === null) return;

    let alive = true;
    renderMarkdownDoc(source)
      .then((result) => alive && (doc = result))
      .catch(() => {});

    return () => {
      alive = false;
    };
  });

  // 是否展示许可证内容；没有可渲染的 README 时直接落到许可证。
  const onLicense = $derived(docTab === 'license' || !(readme && !readme.is_binary));

  // 页签名称：优先使用正文识别出的协议名，其次取文件名中的标识，最后回退 LICENSE。
  const licenseLabel = $derived(
    licenseName ||
      (licenseEntry?.name ?? '')
        .replace(/\.[a-z0-9]+$/i, '')
        .replace(/^(licen[cs]e|copying)[-_ ]*/i, '')
        .split(/[-_ ]+/)
        .filter(Boolean)
        .map((part) =>
          part.length <= 4 && !/\d/.test(part)
            ? part.toUpperCase()
            : part.charAt(0).toUpperCase() + part.slice(1).toLowerCase(),
        )
        .join('') ||
      'LICENSE',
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

  $effect(() => {
    // 仓库或版本变化时回到 README 页签，并清空旧的许可证内容。
    `${repository.id}:${activeRef}`;
    docTab = 'readme';
    tocOpen = false;
    license = null;
    licenseName = '';
    licenseError = '';
  });

  $effect(() => {
    // 许可证文件存在时即读取，正文用于页签标题与内容展示。
    const entry = licenseEntry;
    const revision = activeRef;
    if (!entry) {
      license = null;
      licenseName = '';
      return;
    }

    const controller = new AbortController();
    licenseLoading = true;
    licenseError = '';

    api
      .blob(repository.owner, repository.name, { ref: revision, path: entry.path }, controller.signal)
      .then((data) => {
        license = data;
        licenseName = data.is_binary ? '' : detectLicenseName(data.content);
        licenseLoading = false;
      })
      .catch((cause) => {
        if (cause.name === 'AbortError') return;
        licenseError = cause.message;
        licenseLoading = false;
      });

    return () => controller.abort();
  });

  /// 目录跳转：滚动到对应标题。
  function jumpToHeading(id) {
    tocOpen = false;
    document.getElementById(id)?.scrollIntoView({ behavior: 'smooth', block: 'start' });
  }

  // 常见协议在正文中的识别特征，按优先级排列。
  const LICENSE_SIGNATURES = [
    ['gnu affero general public license', 'AGPL'],
    ['gnu lesser general public license', 'LGPL'],
    ['gnu general public license', 'GPL'],
    ['apache license', 'Apache'],
    ['mozilla public license', 'MPL'],
    ['eclipse public license', 'EPL'],
    ['mit license', 'MIT'],
    ['permission is hereby granted, free of charge', 'MIT'],
    ['isc license', 'ISC'],
    ['redistribution and use in source and binary forms', 'BSD'],
    ['creative commons attribution', 'CC-BY'],
    ['cc0 1.0', 'CC0'],
    ['the unlicense', 'Unlicense'],
  ];

  // 需要紧跟版本号的协议族。
  const VERSIONED_LICENSES = ['AGPL', 'LGPL', 'GPL', 'Apache', 'MPL', 'EPL', 'CC-BY'];

  /// 从许可证正文识别协议名，返回大写驼峰写法，如 MIT、Apache2.0。
  function detectLicenseName(content) {
    const text = content.slice(0, 2000).toLowerCase();
    const family = LICENSE_SIGNATURES.find(([needle]) => text.includes(needle))?.[1];
    if (!family) return '';

    const version = text.match(/version (\d+(?:\.\d+)?)/)?.[1]?.replace(/\.0$/, '');
    return version && VERSIONED_LICENSES.includes(family) ? family + version : family;
  }
</script>

<svelte:window onkeydown={(event) => event.key === 'Escape' && (tocOpen = false)} />

{#if error}
  <p class="py-12 text-center text-[13px] text-ink-500">无法读取仓库内容：{error}</p>
{:else}
  <section class="surface-card">
    {#if path}
      <!-- 子目录内才显示路径，根目录直接开始列表。 -->
      <div
        class="sticky top-0 z-10 flex items-center gap-3 border-b border-line-faint bg-surface/95 px-4 py-2.5 backdrop-blur"
      >
        <nav class="flex min-w-0 flex-wrap items-center gap-0.5 text-[13px]" aria-label="路径">
          <a
            href={projectPath(repository.owner, repository.name, 'code', { ref: activeRef })}
            class="shrink-0 rounded px-1.5 py-1 font-medium text-ink-700 transition-colors hover:text-brand-700"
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
                class="truncate rounded px-1.5 py-1 text-ink-500 transition-colors hover:text-ink-900"
              >
                {crumb.name}
              </a>
            {/if}
          {/each}
        </nav>
      </div>
    {/if}

    {#if !isEmpty}
      <div
        class="flex items-center gap-3 border-b border-line-faint px-4 py-2 text-[12px] text-ink-500"
      >
        <span class="min-w-0 flex-1 pl-7 md:w-[38%] md:flex-none">名称</span>
        <span class="hidden min-w-0 flex-1 truncate md:block">最后提交</span>
        <span class="hidden w-20 shrink-0 text-right sm:block">最后更新</span>
        <span class="hidden w-16 shrink-0 text-right sm:block">大小</span>
      </div>
    {/if}

    {#if loading}
      <div class="divide-y divide-line-faint px-4">
        {#each Array(4) as _, index (index)}
          <div class="flex items-center gap-3 py-2.5">
            <div class="h-4 w-4 animate-pulse rounded bg-surface-strong"></div>
            <div class="h-3.5 w-40 animate-pulse rounded bg-surface-strong"></div>
          </div>
        {/each}
      </div>
    {:else if isEmpty}
      <div class="max-w-xl px-6 py-7">
        <p class="text-[13px] leading-relaxed text-ink-500">
          仓库还没有任何提交。在本地初始化并推送第一个提交后，这里会显示文件与 README。
        </p>
        <pre class="mt-4 overflow-x-auto rounded-lg bg-code p-4 font-mono text-[12px] leading-relaxed text-code-text"><code>git init
git add .
git commit -m "initial commit"
git branch -M {repository.default_branch}
git remote add origin {repository.clone_url}
git push -u origin {repository.default_branch}</code></pre>
        {#if session.user}
          <p class="mt-3 text-[12.5px] text-ink-500">
            推送凭证使用用户名与
            <a href="/tokens" class="link">访问令牌</a>。
          </p>
        {:else}
          <p class="mt-3 text-[12.5px] text-ink-500">
            <a
              href={`/login?next=${encodeURIComponent(projectPath(repository.owner, repository.name, 'code'))}`}
              class="link"
            >
              登录
            </a>
            后即可推送。
          </p>
        {/if}
      </div>
    {:else}
      <div class="divide-y divide-line-faint px-4">
        {#if path}
          <button
            type="button"
            class="flex w-full items-center gap-3 py-2.5 text-left transition-colors hover:bg-surface-hover"
            onclick={() => openTree(parentPath)}
          >
            <Icon name="folder" size={16} class="text-ink-400" />
            <span class="font-mono text-[13px] text-ink-500">..</span>
          </button>
        {/if}

        {#each tree?.entries ?? [] as entry (entry.path)}
          <div class="flex items-center gap-3 py-2.5 transition-colors hover:bg-surface-hover">
            <div class="flex min-w-0 flex-1 items-center gap-3 md:w-[38%] md:flex-none">
              <Icon
                name={entry.kind === 'tree' ? 'folder' : 'file'}
                size={16}
                class={entry.kind === 'tree' ? 'shrink-0 text-brand-500' : 'shrink-0 text-ink-400'}
              />
              <button
                type="button"
                class="min-w-0 flex-1 truncate text-left text-[13.5px] text-ink-800 transition-colors hover:text-brand-700"
                onclick={() => (entry.kind === 'tree' ? openTree(entry.path) : openBlob(entry.path))}
              >
                {entry.name}
              </button>
            </div>
            <span
              class="hidden min-w-0 flex-1 truncate text-[12.5px] text-ink-500 md:block"
              title={entry.last_commit?.title ?? ''}
            >
              {entry.last_commit?.title ?? ''}
            </span>
            <span class="hidden w-20 shrink-0 text-right text-[12px] text-ink-500 sm:block">
              {entry.last_commit ? relativeTime(entry.last_commit.committed_at) : ''}
            </span>
            <span class="hidden w-16 shrink-0 text-right text-[11.5px] tabular-nums text-ink-500 sm:block">
              {entry.kind === 'blob' ? formatBytes(entry.size) : ''}
            </span>
          </div>
        {/each}

        {#if (tree?.entries ?? []).length === 0}
          <p class="py-10 text-center text-[13px] text-ink-500">空目录</p>
        {/if}
      </div>
    {/if}
  </section>

  {#if path === '' && ((readme && !readme.is_binary) || licenseEntry)}
    <section class="surface-card mt-3">
      <!-- 文档区页签栏吸顶，右侧为目录。 -->
      <div
        class="sticky top-0 z-10 flex items-center gap-3 border-b border-line-faint bg-surface/95 px-2 backdrop-blur"
      >
        <div class="flex min-w-0 items-center">
          {#if readme && !readme.is_binary}
            <button
              type="button"
              class="relative shrink-0 px-3 py-2.5 text-[13px] transition-colors
                {!onLicense ? 'font-medium text-ink-900' : 'text-ink-500 hover:text-ink-900'}"
              onclick={() => (docTab = 'readme')}
            >
              README
              {#if !onLicense}
                <span class="absolute inset-x-0 -bottom-px h-0.5 bg-brand-500"></span>
              {/if}
            </button>
          {/if}
          {#if licenseEntry}
            <button
              type="button"
              class="relative shrink-0 px-3 py-2.5 text-[13px] transition-colors
                {onLicense ? 'font-medium text-ink-900' : 'text-ink-500 hover:text-ink-900'}"
              onclick={() => (docTab = 'license')}
            >
              {licenseLabel}
              {#if onLicense}
                <span class="absolute inset-x-0 -bottom-px h-0.5 bg-brand-500"></span>
              {/if}
            </button>
          {/if}
        </div>

        <div class="ml-auto flex shrink-0 items-center gap-3">
          {#if !onLicense && doc.headings.length > 0}
            <div class="relative">
              <button
                type="button"
                class="flex items-center gap-1 text-[12px] text-ink-500 transition-colors hover:text-brand-700"
                aria-expanded={tocOpen}
                onclick={() => (tocOpen = !tocOpen)}
              >
                <Icon name="menu" size={13} class="text-ink-400" />
                目录
              </button>
              {#if tocOpen}
                <div
                  class="fixed inset-0 z-10 cursor-default"
                  role="presentation"
                  onclick={() => (tocOpen = false)}
                ></div>
                <div
                  class="absolute right-0 z-20 mt-2 max-h-[60vh] w-64 overflow-y-auto rounded-lg border border-line-soft bg-surface p-1.5 shadow-panel"
                >
                  {#each doc.headings as heading (heading.id)}
                    <button
                      type="button"
                      class="block w-full truncate rounded px-2 py-1.5 text-left text-[12.5px] text-ink-600 transition-colors hover:bg-surface-hover hover:text-ink-900"
                      style={`padding-left: ${0.5 + (heading.level - 1) * 0.75}rem`}
                      onclick={() => jumpToHeading(heading.id)}
                    >
                      {heading.text}
                    </button>
                  {/each}
                </div>
              {/if}
            </div>
          {/if}

        </div>
      </div>

      {#if onLicense}
        {#if licenseError}
          <p class="px-6 py-8 text-[13px] text-ink-500">无法读取许可证文件：{licenseError}</p>
        {:else if licenseLoading || !license}
          <p class="px-6 py-8 text-[13px] text-ink-500">正在读取许可证文件…</p>
        {:else if license.is_binary}
          <p class="px-6 py-8 text-[13px] text-ink-500">许可证文件为二进制内容，请查看原文件。</p>
        {:else}
          {#if license.truncated}
            <p class="border-b border-line-faint px-4 py-2 text-[12px] text-warning">
              文件较大，仅展示前 512 KB。
            </p>
          {/if}
          <pre
            class="whitespace-pre-wrap px-6 py-6 font-mono text-[12.5px] leading-relaxed text-ink-700 sm:px-8"
          >{license.content}</pre>
        {/if}
      {:else}
        {#if readme.truncated}
          <p class="border-b border-line-faint px-4 py-2 text-[12px] text-warning">
            文件较大，仅渲染前 512 KB。
          </p>
        {/if}
        <div class="markdown-body px-6 py-6 sm:px-8 sm:py-7">
          {@html doc.html}
        </div>
      {/if}
    </section>
  {/if}
{/if}
