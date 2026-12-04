<script>
  // 项目列表行，与首页表头列对齐。
  import Icon from './Icon.svelte';
  import { relativeTime } from '../lib/format.js';

  let { repository } = $props();

  // 仓库名首字母作为图形标识。
  const letter = $derived((repository.name || '?').slice(0, 1).toUpperCase());
  // 公开仓库与私有仓库的可见性标识。
  const isPublic = $derived(repository.visibility === 'public');
</script>

<a
  href={`/${encodeURIComponent(repository.owner)}/${encodeURIComponent(repository.name)}`}
  class="grid items-center gap-4 border-b border-line-faint px-4 py-3 transition last:border-0 hover:bg-surface-hover sm:grid-cols-[minmax(0,1fr)_140px_130px]"
>
  <div class="flex min-w-0 items-center gap-3">
    <span
      class="grid h-8 w-8 shrink-0 place-items-center rounded-md bg-brand-50 text-[13px] font-semibold text-brand-700"
    >
      {letter}
    </span>
    <div class="min-w-0">
      <div class="flex items-center gap-1.5">
        <span class="truncate text-[13.5px] font-medium text-ink-900">{repository.owner}/</span>
        <span class="truncate text-[13.5px] font-semibold text-ink-900">{repository.name}</span>
      </div>
      <p class="mt-0.5 line-clamp-1 text-[12.5px] text-ink-500">
        {repository.description || '暂无描述'}
      </p>
    </div>
  </div>

  <div class="flex items-center gap-1.5 text-[12.5px] text-ink-500 sm:pl-1">
    <Icon name={isPublic ? 'globe' : 'lock'} size={12} class="text-ink-400" />
    {isPublic ? '公开' : '私有'}
  </div>

  <div class="flex items-center gap-1.5 text-[12px] text-ink-500 sm:justify-end">
    <Icon name="clock" size={12} class="text-ink-400" />
    {relativeTime(repository.updated_at)}
  </div>
</a>
