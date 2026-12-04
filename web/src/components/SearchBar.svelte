<script>
  // 顶栏全局搜索：提交后回到首页并按关键字过滤项目，快捷键 / 与 ⌘K 聚焦。
  import Icon from './Icon.svelte';
  import { navigate, queryOf, router } from '../lib/router.svelte.js';

  let input;
  let value = $state('');
  let lastPath = '';

  // 路由变化时同步首页的关键字，保证顶栏与页面筛选一致。
  $effect(() => {
    const path = router.path;
    if (path === lastPath) return;
    lastPath = path;

    const isHome = path === '/' || path.startsWith('/?');
    if (isHome) value = queryOf(path).q || '';
  });

  /// 提交搜索并跳转到首页。
  function submit(event) {
    event.preventDefault();
    const term = value.trim();
    navigate(term ? `/?q=${encodeURIComponent(term)}` : '/');
  }

  /// 全局快捷键：/ 或 ⌘K 聚焦搜索框。
  function onKeydown(event) {
    const target = event.target;
    const typing =
      target instanceof HTMLElement &&
      (target.tagName === 'INPUT' || target.tagName === 'TEXTAREA' || target.isContentEditable);

    if (event.key === '/' && !typing) {
      event.preventDefault();
      input?.focus();
      return;
    }

    if (event.key.toLowerCase() === 'k' && (event.metaKey || event.ctrlKey)) {
      event.preventDefault();
      input?.focus();
    }
  }
</script>

<svelte:window onkeydown={onKeydown} />

<form class="relative hidden w-full max-w-[420px] md:block" role="search" onsubmit={submit}>
  <Icon
    name="search"
    size={14}
    class="pointer-events-none absolute left-2.5 top-1/2 -translate-y-1/2 text-ink-400"
  />
  <input
    bind:this={input}
    bind:value
    class="h-8 w-full rounded-lg border border-line-soft bg-surface pl-8 pr-8 text-[13px] text-ink-900 shadow-panel outline-none transition placeholder:text-ink-400 focus:border-brand-500 focus:ring-2 focus:ring-brand-500/15"
    placeholder="搜索项目…"
    aria-label="搜索项目"
    autocomplete="off"
    onkeydown={(event) => event.key === 'Escape' && input?.blur()}
  />
  <kbd
    class="pointer-events-none absolute right-2 top-1/2 -translate-y-1/2 rounded border border-line-soft bg-surface-muted px-1 font-sans text-[10px] leading-4 text-ink-400"
  >
    /
  </kbd>
</form>
