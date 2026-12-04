<script>
  // 引用选择：分支与标签共用一个下拉面板，用分段标签切换。
  import Icon from './Icon.svelte';

  let {
    branches = [],
    tags = [],
    value = '',
    onchange = () => {},
    branchesHref = '',
  } = $props();

  let open = $state(false);
  let keyword = $state('');
  let searchInput = $state(null);
  let tab = $state('branch');

  // 当前引用是否是标签。
  const isTag = $derived(tags.some((tag) => tag.name === value));

  // 当前标签页对应的列表。
  const items = $derived(tab === 'tag' ? tags : branches);

  // 按关键字过滤名称。
  const filtered = $derived(
    keyword.trim()
      ? items.filter((item) =>
          item.name.toLowerCase().includes(keyword.trim().toLowerCase()),
        )
      : items,
  );

  /// 打开面板并聚焦搜索框。
  function toggle() {
    open = !open;
    keyword = '';
    tab = isTag ? 'tag' : 'branch';
    if (open) setTimeout(() => searchInput?.focus(), 0);
  }

  /// 选择引用后关闭面板。
  function choose(name) {
    open = false;
    if (name !== value) onchange(name);
  }

  /// 点击面板外部时收起。
  function handleWindowClick(event) {
    if (open && !event.target.closest('[data-branch-select]')) open = false;
  }
</script>

<svelte:window
  onclick={handleWindowClick}
  onkeydown={(event) => event.key === 'Escape' && (open = false)}
/>

<div class="relative" data-branch-select>
  <button
    type="button"
    class="flex h-8 items-center gap-1.5 rounded-md border border-line-strong bg-surface px-2.5 text-[13px] font-medium text-ink-800 transition-colors hover:border-line-hover"
    onclick={toggle}
    aria-haspopup="listbox"
    aria-expanded={open}
  >
    <Icon name={isTag ? 'tag' : 'branch'} size={14} class="shrink-0 text-ink-400" />
    <span class="max-w-[12rem] truncate">{value || '选择分支或标签'}</span>
    <Icon name="chevron-down" size={12} class="shrink-0 text-ink-400" />
  </button>

  {#if open}
    <div
      class="absolute left-0 top-[calc(100%+6px)] z-50 w-[320px] max-w-[calc(100vw-2rem)] overflow-hidden rounded-lg border border-line bg-surface shadow-xl"
    >
      <div class="space-y-2 border-b border-line-faint p-2">
        <div class="flex gap-1">
          {#each [['branch', '分支', branches.length], ['tag', '标签', tags.length]] as [key, label, count] (key)}
            <button
              type="button"
              class="flex-1 rounded-md px-2 py-1.5 text-[12.5px] transition-colors
                {tab === key
                  ? 'bg-surface-muted font-medium text-ink-900'
                  : 'text-ink-500 hover:bg-surface-hover hover:text-ink-900'}"
              onclick={() => (tab = key)}
            >
              {label}
              <span class="ml-1 text-ink-400">{count}</span>
            </button>
          {/each}
        </div>

        <div class="relative">
          <Icon
            name="search"
            size={13}
            class="pointer-events-none absolute left-2.5 top-1/2 -translate-y-1/2 text-ink-400"
          />
          <input
            bind:this={searchInput}
            bind:value={keyword}
            class="h-8 w-full rounded-md border border-line-strong bg-surface pl-8 pr-2 text-[12.5px] text-ink-900 placeholder:text-ink-400 focus:border-brand-500 focus:outline-none"
            placeholder={tab === 'tag' ? '查找标签' : '查找分支'}
            aria-label={tab === 'tag' ? '查找标签' : '查找分支'}
          />
        </div>
      </div>

      <div class="max-h-64 overflow-y-auto py-1" role="listbox" aria-label="引用列表">
        {#each filtered as item (item.name)}
          <button
            type="button"
            role="option"
            aria-selected={item.name === value}
            class="flex w-full items-center gap-2 px-3 py-1.5 text-left text-[12.5px] transition-colors hover:bg-surface-hover
              {item.name === value ? 'font-medium text-ink-900' : 'text-ink-600'}"
            onclick={() => choose(item.name)}
          >
            <Icon
              name={tab === 'tag' ? 'tag' : 'branch'}
              size={12}
              class="shrink-0 text-ink-400"
            />
            <span class="min-w-0 flex-1 truncate font-mono">{item.name}</span>
            {#if tab === 'tag'}
              <span class="shrink-0 font-mono text-[11px] text-ink-400">{item.target.slice(0, 7)}</span>
            {/if}
            {#if item.name === value}
              <Icon name="check" size={13} class="shrink-0 text-brand-600" />
            {/if}
          </button>
        {/each}

        {#if filtered.length === 0}
          <p class="px-3 py-6 text-center text-[12px] text-ink-500">
            没有匹配的{tab === 'tag' ? '标签' : '分支'}
          </p>
        {/if}
      </div>

      {#if branchesHref}
        <a
          href={branchesHref}
          class="block border-t border-line-faint px-3 py-2 text-[12px] text-brand-700 transition-colors hover:bg-surface-hover"
        >
          {tab === 'tag' ? '查看全部标签' : '查看全部分支'}
        </a>
      {/if}
    </div>
  {/if}
</div>
