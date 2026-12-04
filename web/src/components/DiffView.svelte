<script>
  // 改动视图：提交改动与两提交对比共用，支持列表、文件列表与文件树三种布局。
  import Icon from './Icon.svelte';
  import DiffFile from './DiffFile.svelte';
  import { api } from '../lib/api.js';
  import { highlightLines, languageOf } from '../lib/highlight.js';
  import { flattenFileTree } from '../lib/diff.js';
  import { navigate, projectPath } from '../lib/router.svelte.js';
  import { absoluteTime, commitBody, commitTitle, relativeTime, shortSha } from '../lib/format.js';

  let { repository, mode = 'commit', revision = '', from = '', to = '', mergeBase = false } = $props();

  let diff = $state(null);
  let loading = $state(true);
  let error = $state('');
  // 布局方式：列表堆叠、左侧扁平文件列表、左侧文件树。
  let layout = $state('list');
  // 分栏布局下选中的文件。
  let selected = $state('');
  // 对比区间表单，提交时写回地址。
  let form = $state({ from: '', to: '', mergeBase: false });
  // 分支与标签名，供对比输入框提示。
  let refs = $state([]);
  // 上下文行数，改动折叠范围。
  let context = $state(3);
  // 已展开的文件与其差异区块。
  let hunksByPath = $state({});
  let openFiles = $state({});
  // 正在拉取差异的文件。
  let pending = $state({});
  // 已高亮的文件：路径到新旧两版 token 的映射。
  let highlighted = $state({});

  // 可选的上下文行数。
  const CONTEXT_OPTIONS = [
    { value: 3, label: '3 行' },
    { value: 10, label: '10 行' },
    { value: 100_000, label: '完整上下文' },
  ];

  // 布局切换项。
  const LAYOUT_OPTIONS = [
    { value: 'list', label: '全部' },
    { value: 'flat', label: '文件列表' },
    { value: 'tree', label: '文件树' },
  ];

  // 超过该行数的文件不做语法高亮，避免大文件重复渲染。
  const HIGHLIGHT_LINE_LIMIT = 3000;

  // 侧边栏数据，文件树按目录层级展开。
  const sidebarRows = $derived.by(() => {
    if (!diff) return [];
    if (layout !== 'tree') {
      return diff.files.map((file) => ({ name: file.path, depth: 0, file }));
    }
    return flattenFileTree(diff.files);
  });

  // 分栏布局下当前选中的文件。
  const selectedFile = $derived(diff?.files.find((file) => file.path === selected) ?? null);

  $effect(() => {
    // 目标提交、对比区间、上下文或基准方式变化时重新计算。
    const repoId = repository.id;
    const mergeBaseValue = mergeBase;
    const controller = new AbortController();
    loading = true;
    error = '';
    diff = null;
    hunksByPath = {};
    openFiles = {};
    pending = {};
    highlighted = {};
    selected = '';

    const options = { context, hunks: false };
    const request =
      mode === 'commit'
        ? api.commitDiff(
            repository.owner,
            repository.name,
            { ...options, ref: revision },
            controller.signal,
          )
        : api.compare(
            repository.owner,
            repository.name,
            { ...options, from, to, mergeBase: mergeBaseValue },
            controller.signal,
          );

    request
      .then((data) => {
        diff = data;
        loading = false;
        if (data.files.length === 0) return;

        // 列表布局下文件较少时直接展开，分栏布局下默认选中首个文件。
        if (layout === 'list') {
          if (data.files.length > 3) return;
          for (const file of data.files) {
            if (file.binary) continue;
            openFiles[file.path] = true;
            loadHunks(file);
          }
          return;
        }

        const first = data.files.find((file) => !file.binary) ?? data.files[0];
        selectFile(first);
      })
      .catch((cause) => {
        if (cause.name === 'AbortError') return;
        error = cause.message;
        loading = false;
      });

    return () => controller.abort();
  });

  $effect(() => {
    // 对比模式下拉取分支与标签名，作为输入框的候选。
    const repoId = repository.id;
    const compareMode = mode === 'compare';
    const controller = new AbortController();
    refs = [];
    if (!compareMode) return;

    Promise.all([
      api.branches(repository.owner, repository.name, controller.signal),
      api.tags(repository.owner, repository.name, controller.signal),
    ])
      .then(([branches, tags]) => (refs = [...branches, ...tags].map((item) => item.name)))
      .catch(() => (refs = []));

    return () => controller.abort();
  });

  $effect(() => {
    // 地址上的区间变化后同步表单。
    form = { from, to, mergeBase };
  });

  /// 拉取单个文件的行级差异，随后自动高亮。
  async function loadHunks(file) {
    if (hunksByPath[file.path] || pending[file.path]) return;
    pending[file.path] = true;

    try {
      const options = { context, path: file.path, hunks: true };
      const data =
        mode === 'commit'
          ? await api.commitDiff(repository.owner, repository.name, { ...options, ref: revision })
          : await api.compare(repository.owner, repository.name, {
              ...options,
              from,
              to,
              mergeBase,
            });
      hunksByPath[file.path] = data.files[0]?.hunks ?? [];
    } catch {
      hunksByPath[file.path] = [];
    }

    pending[file.path] = false;
    loadHighlight(file);
  }

  /// 读取新旧两版内容并高亮；语言未知或改动过大时跳过。
  async function loadHighlight(file) {
    if (highlighted[file.path] || file.binary) return;
    if (!languageOf(file.path)) return;
    if (file.additions + file.deletions > HIGHLIGHT_LINE_LIMIT) return;

    highlighted[file.path] = { old: null, new: null };
    const [before, after] = await Promise.all([
      file.status === 'added'
        ? null
        : api
            .blob(repository.owner, repository.name, {
              ref: diff.base?.id ?? diff.head.id,
              path: file.previous_path ?? file.path,
            })
            .catch(() => null),
      file.status === 'deleted'
        ? null
        : api
            .blob(repository.owner, repository.name, { ref: diff.head.id, path: file.path })
            .catch(() => null),
    ]);

    const [oldTokens, newTokens] = await Promise.all([
      before && !before.is_binary ? highlightLines(before.content, file.path) : null,
      after && !after.is_binary ? highlightLines(after.content, file.path) : null,
    ]);

    highlighted[file.path] = { old: oldTokens, new: newTokens };
  }

  /// 展开或收起单个文件。
  function toggleFile(file) {
    if (openFiles[file.path]) {
      openFiles[file.path] = false;
      return;
    }
    openFiles[file.path] = true;
    loadHunks(file);
  }

  /// 分栏布局下切换文件。
  function selectFile(file) {
    selected = file.path;
    if (!file.binary) loadHunks(file);
  }

  /// 展开全部文件。
  function expandAll() {
    for (const file of diff?.files ?? []) {
      if (file.binary) continue;
      openFiles[file.path] = true;
      loadHunks(file);
    }
  }

  /// 收起全部文件。
  function collapseAll() {
    openFiles = {};
  }

  /// 切换布局。
  function switchLayout(value) {
    layout = value;
    if (value === 'list' || !diff) return;
    const first = diff.files.find((file) => !file.binary) ?? diff.files[0];
    if (!selected && first) selectFile(first);
  }

  /// 提交对比表单。
  function submitCompare(event) {
    event.preventDefault();
    navigate(
      projectPath(repository.owner, repository.name, 'compare', {
        from: form.from.trim(),
        to: form.to.trim(),
        mergeBase: form.mergeBase,
      }),
    );
  }

  /// 交换对比区间。
  function swapCompare() {
    form = { from: form.to, to: form.from, mergeBase: form.mergeBase };
  }
</script>

<div>
  {#if loading}
    <div class="space-y-3">
      <div class="surface-card px-5 py-4">
        <div class="h-4 w-1/2 animate-pulse rounded bg-surface-strong"></div>
        <div class="mt-2 h-3 w-1/3 animate-pulse rounded bg-surface-inset"></div>
      </div>
      {#each Array(3) as _, index (index)}
        <div class="surface-card overflow-hidden">
          <div class="border-b border-line-soft bg-surface-muted px-4 py-2.5">
            <div class="h-3.5 w-1/3 animate-pulse rounded bg-surface-strong"></div>
          </div>
          <div class="space-y-2 px-4 py-3">
            {#each Array(4) as _, row (row)}
              <div class="h-3 animate-pulse rounded bg-surface-inset" style="width:{40 + ((row * 13) % 50)}%"></div>
            {/each}
          </div>
        </div>
      {/each}
    </div>
  {:else if error}
    <div class="surface-card px-5 py-10 text-center">
      <p class="text-[14px] font-medium">无法读取改动</p>
      <p class="mt-1 text-[13px] text-ink-500">{error}</p>
    </div>
  {:else if diff}
    <div class="surface-card mb-3 px-5 py-4">
      {#if mode === 'commit'}
        <p class="break-words text-[15px] font-semibold leading-snug text-ink-900">
          {commitTitle(diff.head.message) || '(无提交信息)'}
        </p>
        {#if commitBody(diff.head.message)}
          <p class="mt-1.5 whitespace-pre-line break-words text-[13px] leading-relaxed text-ink-600">
            {commitBody(diff.head.message)}
          </p>
        {/if}
        <div class="mt-2 flex flex-wrap items-center gap-x-2 gap-y-1 text-[12px] text-ink-500">
          <span class="font-medium text-ink-700">{diff.head.author_name}</span>
          <span>提交于</span>
          <span title={absoluteTime(diff.head.committed_at)}>{relativeTime(diff.head.committed_at)}</span>
          <code
            class="rounded border border-line-soft bg-surface-muted px-1.5 py-0.5 font-mono text-[11px]"
            title={diff.head.id}
          >
            {shortSha(diff.head.id)}
          </code>
          {#if diff.base}
            <span>对比父提交</span>
            <code
              class="rounded border border-line-soft bg-surface-muted px-1.5 py-0.5 font-mono text-[11px]"
              title={diff.base.id}
            >
              {shortSha(diff.base.id)}
            </code>
            <a
              href={projectPath(repository.owner, repository.name, 'compare', {
                from: diff.base.id,
                to: diff.head.id,
              })}
              class="font-medium text-brand-700 hover:underline"
            >
              与任意提交对比
            </a>
          {/if}
        </div>
      {:else}
        <form class="flex flex-wrap items-center gap-2" onsubmit={submitCompare}>
          <input
            class="input w-40 font-mono text-[12.5px]"
            list="forge-compare-refs"
            placeholder="基准提交"
            bind:value={form.from}
            aria-label="基准提交"
          />
          <button
            type="button"
            class="btn btn-ghost btn-sm"
            onclick={swapCompare}
            title="交换对比方向"
            aria-label="交换对比方向"
          >
            <Icon name="swap" size={13} />
          </button>
          <input
            class="input w-40 font-mono text-[12.5px]"
            list="forge-compare-refs"
            placeholder="目标提交"
            bind:value={form.to}
            aria-label="目标提交"
          />
          <label class="flex items-center gap-1.5 text-[12px] text-ink-600">
            <input type="checkbox" bind:checked={form.mergeBase} />
            从共同祖先开始
          </label>
          <button type="submit" class="btn btn-secondary btn-sm">对比</button>
          <datalist id="forge-compare-refs">
            <option value="HEAD"></option>
            {#each refs as name (name)}
              <option value={name}></option>
            {/each}
          </datalist>
        </form>

        <div class="mt-2 flex flex-wrap items-center gap-2 text-[12px] text-ink-500">
          <span>当前区间</span>
          {#if diff.base}
            <code class="rounded border border-line-soft bg-surface-muted px-1.5 py-0.5 font-mono text-[11px]">
              {shortSha(diff.base.id)}
            </code>
          {:else}
            <span class="badge">空树</span>
          {/if}
          <Icon name="chevron-right" size={12} class="text-ink-400" />
          <code class="rounded border border-line-soft bg-surface-muted px-1.5 py-0.5 font-mono text-[11px]">
            {shortSha(diff.head.id)}
          </code>
          {#if mergeBase}
            <span class="badge">共同祖先</span>
          {/if}
          <a
            href={projectPath(repository.owner, repository.name, 'commit', { path: diff.head.id })}
            class="ml-auto font-medium text-brand-700 hover:underline"
          >
            查看该提交
          </a>
        </div>
      {/if}

      <div class="mt-2 flex flex-wrap items-center gap-3 text-[12px]">
        <span class="text-ink-500">{diff.files.length} 个文件改动</span>
        <span class="font-medium text-success">+{diff.additions}</span>
        <span class="font-medium text-danger">−{diff.deletions}</span>
        <div class="ml-auto flex items-center gap-1.5">
          {#each LAYOUT_OPTIONS as option (option.value)}
            <button
              type="button"
              class="rounded px-1.5 py-0.5 text-[11.5px] font-medium {layout === option.value
                ? 'bg-surface-strong text-ink-900'
                : 'text-ink-500 hover:bg-surface-hover'}"
              onclick={() => switchLayout(option.value)}
            >
              {option.label}
            </button>
          {/each}
          <span class="mx-1 h-3 w-px bg-line-soft"></span>
          {#each CONTEXT_OPTIONS as option (option.value)}
            <button
              type="button"
              class="rounded px-1.5 py-0.5 text-[11.5px] font-medium {context === option.value
                ? 'bg-surface-strong text-ink-900'
                : 'text-ink-500 hover:bg-surface-hover'}"
              onclick={() => (context = option.value)}
            >
              {option.label}
            </button>
          {/each}
          {#if layout === 'list' && diff.files.length > 0}
            <span class="mx-1 h-3 w-px bg-line-soft"></span>
            <button
              type="button"
              class="rounded px-1.5 py-0.5 text-[11.5px] font-medium text-ink-500 hover:bg-surface-hover"
              onclick={expandAll}
            >
              全部展开
            </button>
            <button
              type="button"
              class="rounded px-1.5 py-0.5 text-[11.5px] font-medium text-ink-500 hover:bg-surface-hover"
              onclick={collapseAll}
            >
              全部收起
            </button>
          {/if}
        </div>
      </div>
      {#if diff.truncated}
        <p class="mt-2 text-[12px] text-warning">改动文件过多，仅展示前 200 个文件。</p>
      {/if}
    </div>

    {#if diff.files.length === 0}
      <div class="surface-card px-5 py-14 text-center">
        <p class="text-[14px] font-medium">没有文件改动</p>
        <p class="mt-1 text-[13px] text-ink-500">两次提交的内容完全一致。</p>
      </div>
    {:else if layout === 'list'}
      <div class="space-y-3">
        {#each diff.files as file (file.path)}
          <DiffFile
            {repository}
            {file}
            hunks={hunksByPath[file.path] ?? []}
            open={Boolean(openFiles[file.path])}
            pending={Boolean(pending[file.path])}
            highlighted={highlighted[file.path]}
            headId={diff.head.id}
            ontoggle={toggleFile}
          />
        {/each}
      </div>
    {:else}
      <div class="grid gap-3 md:grid-cols-[16rem_1fr]">
        <aside class="surface-card min-w-0 self-start overflow-hidden">
          <p class="border-b border-line-soft px-3 py-2 text-[12px] text-ink-500">
            {diff.files.length} 个文件
          </p>
          <div class="max-h-[70vh] overflow-auto py-1">
            {#each sidebarRows as row, index (row.name + index)}
              {#if row.file}
                <button
                  type="button"
                  class="flex w-full items-center gap-1.5 py-1 pr-2 text-left text-[12.5px] {selected ===
                  row.file.path
                    ? 'bg-brand-50 font-medium text-brand-700'
                    : 'text-ink-700 hover:bg-surface-hover'}"
                  style="padding-left:{0.5 + row.depth * 0.85}rem"
                  onclick={() => selectFile(row.file)}
                  title={row.file.path}
                >
                  <Icon name="file" size={12} class="shrink-0 text-ink-400" />
                  <span class="min-w-0 truncate">{row.name}</span>
                  <span class="ml-auto shrink-0 font-mono text-[10.5px] text-ink-400">
                    +{row.file.additions} −{row.file.deletions}
                  </span>
                </button>
              {:else}
                <p
                  class="flex items-center gap-1.5 py-1 text-[12px] text-ink-500"
                  style="padding-left:{0.5 + row.depth * 0.85}rem"
                >
                  <Icon name="folder" size={12} class="shrink-0 text-ink-400" />
                  <span class="truncate">{row.name}</span>
                </p>
              {/if}
            {/each}
          </div>
        </aside>

        <div class="min-w-0">
          {#if selectedFile}
            {#key selectedFile.path}
              <DiffFile
                {repository}
                file={selectedFile}
                hunks={hunksByPath[selectedFile.path] ?? []}
                open={true}
                pending={Boolean(pending[selectedFile.path])}
                highlighted={highlighted[selectedFile.path]}
                headId={diff.head.id}
              />
            {/key}
          {:else}
            <div class="surface-card px-5 py-14 text-center">
              <p class="text-[14px] font-medium">选择左侧文件</p>
              <p class="mt-1 text-[13px] text-ink-500">点击文件查看该文件的行级改动。</p>
            </div>
          {/if}
        </div>
      </div>
    {/if}
  {/if}
</div>
