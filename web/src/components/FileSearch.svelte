<script>
  // 文件搜索：按路径关键字过滤，结果直接跳到对应文件。
  import Icon from './Icon.svelte';
  import { api } from '../lib/api.js';
  import { navigate, projectPath } from '../lib/router.svelte.js';

  let { repository, activeRef = '' } = $props();

  let keyword = $state('');
  let results = $state([]);
  let open = $state(false);
  let loading = $state(false);
  let highlight = $state(-1);
  let timer = 0;
  let controller = null;

  // 有关键字才展示面板。
  const active = $derived(open && keyword.trim().length > 0);

  /// 关闭结果面板。
  function close() {
    open = false;
    highlight = -1;
  }

  /// 打开某个文件并清空搜索。
  function choose(match) {
    keyword = '';
    results = [];
    close();
    navigate(
      projectPath(repository.owner, repository.name, 'blob', {
        path: match.path,
        ref: activeRef,
      }),
    );
  }

  /// 键盘导航结果列表。
  function handleKey(event) {
    if (event.key === 'Escape') {
      close();
      return;
    }
    if (!results.length) return;

    if (event.key === 'ArrowDown') {
      event.preventDefault();
      highlight = (highlight + 1) % results.length;
      return;
    }
    if (event.key === 'ArrowUp') {
      event.preventDefault();
      highlight = (highlight - 1 + results.length) % results.length;
      return;
    }
    if (event.key === 'Enter') {
      event.preventDefault();
      choose(results[highlight >= 0 ? highlight : 0]);
    }
  }

  /// 点击面板外部时收起。
  function handleWindowClick(event) {
    if (active && !event.target.closest('[data-file-search]')) close();
  }

  // 关键字变化时防抖查询。
  $effect(() => {
    const query = keyword.trim();
    const revision = activeRef;
    const repoId = repository.id;
    clearTimeout(timer);
    controller?.abort();

    if (!query) {
      results = [];
      return;
    }

    timer = setTimeout(() => {
      const next = new AbortController();
      controller = next;
      loading = true;

      api
        .searchFiles(repository.owner, repository.name, { ref: revision, q: query }, next.signal)
        .then((data) => {
          results = data;
          highlight = -1;
          open = true;
        })
        .catch((cause) => {
          if (cause.name !== 'AbortError') results = [];
        })
        .finally(() => {
          if (controller === next) loading = false;
        });
    }, 200);

    return () => {
      clearTimeout(timer);
      controller?.abort();
    };
  });
</script>

<svelte:window onclick={handleWindowClick} />

<div class="relative min-w-0" data-file-search>
  <Icon
    name="search"
    size={14}
    class="pointer-events-none absolute left-2.5 top-1/2 -translate-y-1/2 text-ink-400"
  />
  <input
    bind:value={keyword}
    onfocus={() => keyword.trim() && (open = true)}
    onkeydown={handleKey}
    class="h-8 w-full rounded-md border border-line-strong bg-surface pl-8 pr-2.5 text-[13px] text-ink-900 placeholder:text-ink-400 focus:border-brand-500 focus:outline-none"
    placeholder="转到文件"
    aria-label="转到文件"
  />

  {#if active}
    <div
      class="absolute left-0 top-[calc(100%+6px)] z-50 w-full min-w-[280px] max-w-[calc(100vw-2rem)] overflow-hidden rounded-lg border border-line bg-surface shadow-xl"
    >
      {#if results.length === 0}
        <p class="px-3 py-6 text-center text-[12px] text-ink-500">
          {loading ? '搜索中…' : '没有匹配的文件'}
        </p>
      {:else}
        <ul class="max-h-72 overflow-y-auto py-1">
          {#each results as match, index (match.path)}
            <li>
              <a
                href={projectPath(repository.owner, repository.name, 'blob', {
                  path: match.path,
                  ref: activeRef,
                })}
                class="flex items-center gap-2 px-3 py-1.5 text-[12.5px] text-ink-600 transition-colors hover:bg-surface-hover
                  {index === highlight ? 'bg-surface-hover text-ink-900' : ''}"
                onclick={() => choose(match)}
              >
                <Icon name="file" size={13} class="shrink-0 text-ink-400" />
                <span class="min-w-0 truncate font-mono">{match.path}</span>
              </a>
            </li>
          {/each}
        </ul>
      {/if}
    </div>
  {/if}
</div>
