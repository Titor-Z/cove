<script>
  // 最新提交：收起时与被参考页一致的摘要条，点击展开完整提交信息。
  import Icon from './Icon.svelte';
  import CopyButton from './CopyButton.svelte';
  import { projectPath } from '../lib/router.svelte.js';
  import { relativeTime } from '../lib/format.js';

  let { repository, commit } = $props();

  let expanded = $state(false);

  // 提交说明首行为标题，其余为正文。
  const title = $derived(commit.message.split('\n')[0] || '无提交说明');
  const body = $derived(commit.message.split('\n').slice(1).join('\n').trim());

  // 作者首字母作为头像占位。
  const initial = $derived((commit.author_name || '?').trim().charAt(0).toUpperCase());

  // 提交历史地址。
  const historyHref = $derived(projectPath(repository.owner, repository.name, 'commits'));

  // 切换到其他提交时收起。
  $effect(() => {
    commit.id;
    expanded = false;
  });
</script>

<section class="surface-card">
  <div class="flex items-center gap-3 px-4 py-3">
    <button
      type="button"
      class="flex min-w-0 flex-1 items-center gap-3 text-left"
      onclick={() => (expanded = !expanded)}
      aria-expanded={expanded}
      aria-controls="latest-commit-detail"
    >
      <span
        class="grid h-8 w-8 shrink-0 place-items-center rounded-full bg-surface-inset text-[12px] font-semibold text-ink-600"
        aria-hidden="true"
      >
        {initial}
      </span>

      <span class="min-w-0 flex-1">
        <span class="block truncate text-[13.5px] font-semibold text-ink-900">{title}</span>
        <span class="mt-0.5 block truncate text-[12.5px] text-ink-500">
          {commit.author_name}
          <span class="text-ink-400">·</span>
          提交于 {relativeTime(commit.committed_at)}
        </span>
      </span>

      <Icon
        name="chevron-down"
        size={14}
        class="shrink-0 text-ink-400 transition-transform duration-200 {expanded
          ? 'rotate-180'
          : ''}"
      />
    </button>

    <div class="flex shrink-0 items-center gap-1.5">
      <code
        class="hidden rounded bg-surface-muted px-1.5 py-0.5 font-mono text-[11.5px] text-ink-600 sm:block"
        title={commit.id}
      >
        {commit.short_id}
      </code>
      <CopyButton value={commit.id} label="复制提交哈希" compact />
      <a href={historyHref} class="btn btn-ghost btn-sm">历史</a>
    </div>
  </div>

  <div
    id="latest-commit-detail"
    class="grid transition-[grid-template-rows] duration-200 ease-[cubic-bezier(0.23,1,0.32,1)] {expanded
      ? 'grid-rows-[1fr]'
      : 'grid-rows-[0fr]'}"
  >
    <div class="overflow-hidden">
      <div class="max-h-[40vh] overflow-y-auto border-t border-line-faint px-4 py-3">
        {#if body}
          <p class="whitespace-pre-wrap text-[13px] leading-relaxed text-ink-600">{body}</p>
          <div class="my-3 h-px bg-line-faint"></div>
        {/if}

        <dl class="space-y-2 text-[12.5px]">
          <div class="flex gap-3">
            <dt class="w-16 shrink-0 text-ink-500">提交</dt>
            <dd class="min-w-0 break-all font-mono text-ink-800">{commit.id}</dd>
          </div>
          <div class="flex gap-3">
            <dt class="w-16 shrink-0 text-ink-500">作者</dt>
            <dd class="min-w-0 break-all text-ink-800">
              {commit.author_name} &lt;{commit.author_email}&gt;
            </dd>
          </div>
          <div class="flex gap-3">
            <dt class="w-16 shrink-0 text-ink-500">父提交</dt>
            <dd class="text-ink-800">{commit.parents.length} 个</dd>
          </div>
        </dl>
      </div>
    </div>
  </div>
</section>
