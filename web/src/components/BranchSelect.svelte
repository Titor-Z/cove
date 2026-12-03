<script>
  // 分支选择器。选择后由调用方决定跳转地址。
  import Icon from './Icon.svelte';

  let { branches = [], value = '', onchange = () => {} } = $props();
</script>

<div class="relative">
  <Icon
    name="branch"
    size={14}
    class="pointer-events-none absolute left-2.5 top-1/2 -translate-y-1/2 text-ink-400"
  />
  <select
    class="h-8 cursor-pointer appearance-none rounded-md border border-line-strong bg-surface pl-8 pr-8 text-[13px] font-medium text-ink-800 transition hover:border-line-hover focus:border-brand-500 focus:outline-none"
    value={value}
    onchange={(event) => onchange(event.currentTarget.value)}
    aria-label="切换分支"
  >
    {#if branches.length === 0}
      <option value="">暂无分支</option>
    {/if}
    {#each branches as branch (branch.name)}
      <option value={branch.name}>{branch.name}</option>
    {/each}
  </select>
  <Icon
    name="chevron-down"
    size={12}
    class="pointer-events-none absolute right-2.5 top-1/2 -translate-y-1/2 text-ink-400"
  />
</div>
