<script>
  // 克隆菜单：GitHub 风格的面板，HTTPS 与 SSH 以分段控件切换。
  import Icon from './Icon.svelte';
  import CopyButton from './CopyButton.svelte';
  import { meta } from '../lib/meta.svelte.js';

  let { repository } = $props();

  let open = $state(false);
  let tab = $state('https');

  // SSH 克隆地址，仅在 SSH 服务启用时提供。
  const sshCloneUrl = $derived(
    meta.sshUrl ? `${meta.sshUrl}/${repository.owner}/${repository.name}.git` : '',
  );

  // 当前展示的克隆地址。
  const activeUrl = $derived(tab === 'ssh' && sshCloneUrl ? sshCloneUrl : repository.clone_url);

  /// 点击菜单外部时收起。
  function handleWindowClick(event) {
    if (open && !event.target.closest('[data-clone-menu]')) open = false;
  }
</script>

<svelte:window
  onclick={handleWindowClick}
  onkeydown={(event) => event.key === 'Escape' && (open = false)}
/>

<div class="relative" data-clone-menu>
  <button
    type="button"
    class="btn btn-primary"
    onclick={() => (open = !open)}
    aria-haspopup="dialog"
    aria-expanded={open}
  >
    <Icon name="copy" size={13} />
    克隆
    <Icon name="chevron-down" size={12} />
  </button>

  {#if open}
    <div
      class="absolute right-0 top-[calc(100%+8px)] z-50 w-[360px] max-w-[calc(100vw-2rem)] rounded-lg border border-line bg-surface p-3 shadow-xl"
      role="dialog"
      aria-label="克隆仓库"
    >
      <div class="flex gap-0.5 rounded-md bg-surface-muted p-0.5 text-[12px]">
        <button
          type="button"
          class="flex-1 rounded px-2 py-1 transition-colors {tab === 'https'
            ? 'bg-surface font-medium text-ink-900 shadow-sm'
            : 'text-ink-500 hover:text-ink-800'}"
          onclick={() => (tab = 'https')}
          aria-pressed={tab === 'https'}
        >
          HTTPS
        </button>
        {#if sshCloneUrl}
          <button
            type="button"
            class="flex-1 rounded px-2 py-1 transition-colors {tab === 'ssh'
              ? 'bg-surface font-medium text-ink-900 shadow-sm'
              : 'text-ink-500 hover:text-ink-800'}"
            onclick={() => (tab = 'ssh')}
            aria-pressed={tab === 'ssh'}
          >
            SSH
          </button>
        {/if}
      </div>

      <div class="mt-2 flex items-center gap-1.5">
        <input
          class="h-8 min-w-0 flex-1 truncate rounded-md border border-line-strong bg-surface px-2.5 font-mono text-[11.5px] text-ink-700 focus:border-brand-500 focus:outline-none"
          value={activeUrl}
          readonly
          aria-label="克隆地址"
          onfocus={(event) => event.currentTarget.select()}
        />
        <CopyButton value={activeUrl} label="复制克隆地址" compact />
      </div>

      <p class="mt-2.5 text-[11.5px] leading-relaxed text-ink-500">
        {#if tab === 'ssh'}
          使用已上传的公钥认证，无需密码。
        {:else}
          HTTPS 推送使用用户名与
          <a href="/tokens" class="link">访问令牌</a>
          作为密码。
        {/if}
      </p>
    </div>
  {/if}
</div>
