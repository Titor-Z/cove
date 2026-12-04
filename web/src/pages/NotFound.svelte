<script>
  // 404 页面。
  import Icon from '../components/Icon.svelte';
</script>

<main class="flex min-h-[calc(100vh-7rem)] flex-col items-center justify-center px-6 text-center">
  <span class="mb-4 grid h-12 w-12 place-items-center rounded-full bg-surface-muted text-ink-400">
    <Icon name="search" size={22} />
  </span>
  <p class="text-[12px] font-semibold uppercase tracking-widest text-ink-400">404</p>
  <h1 class="mt-1 text-[20px] font-semibold">页面不存在</h1>
  <p class="mt-1.5 text-[13px] text-ink-500">地址可能已变更，或者从未存在。</p>
  <a href="/" class="btn btn-secondary mt-5">返回首页</a>
</main>
