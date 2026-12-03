<script>
  // 仓库卡片，用于首页项目列表。
  import Icon from './Icon.svelte';
  import { relativeTime } from '../lib/format.js';

  let { repository } = $props();

  // 仓库名首字母作为图形标识。
  const letter = $derived((repository.name || '?').slice(0, 1).toUpperCase());
  // 公开仓库使用绿色标识，私有仓库使用灰色锁。
  const isPublic = $derived(repository.visibility === 'public');
</script>

<a
  href={`/${encodeURIComponent(repository.owner)}/${encodeURIComponent(repository.name)}`}
  class="card group flex flex-col p-4 transition hover:-translate-y-px hover:border-line-hover hover:shadow-[0_6px_20px_-12px_rgba(31,30,36,0.35)]"
>
  <div class="flex items-start gap-3">
    <span
      class="grid h-9 w-9 shrink-0 place-items-center rounded-lg border border-line-soft bg-gradient-to-br from-surface-muted to-surface-inset text-[15px] font-bold text-ink-700"
    >
      {letter}
    </span>

    <div class="min-w-0 flex-1">
      <div class="flex items-center gap-2">
        <span class="truncate text-[14px] font-semibold group-hover:text-brand-700">
          {repository.name}
        </span>
        <span class:bg-success-soft={isPublic} class:text-success-strong={isPublic} class:border-success-line={isPublic} class="badge">
          <Icon name={isPublic ? 'globe' : 'lock'} size={10} />
          {isPublic ? '公开' : '私有'}
        </span>
      </div>

      <p class="mt-1.5 line-clamp-2 min-h-[2.6em] text-[13px] leading-relaxed text-ink-500">
        {repository.description || '暂无描述'}
      </p>

      <div class="mt-3 flex items-center justify-between gap-2 text-[11px] text-ink-400">
        <span class="truncate">{repository.owner}</span>
        <span class="flex shrink-0 items-center gap-1">
          <Icon name="clock" size={11} />
          {relativeTime(repository.updated_at)}
        </span>
      </div>
    </div>
  </div>
</a>
