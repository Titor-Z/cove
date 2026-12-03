<script>
  // 404 页面。
  import Icon from '../components/Icon.svelte';
</script>

<main class="mx-auto flex min-h-[calc(100vh-3.5rem)] max-w-[420px] flex-col items-center justify-center px-4 text-center">
  <span class="mb-4 grid h-12 w-12 place-items-center rounded-full bg-surface-soft text-ink-400">
    <Icon name="search" size={22} />
  </span>
  <p class="text-[13px] font-medium uppercase tracking-widest text-ink-400">404</p>
  <h1 class="mt-1 text-[20px] font-semibold">页面不存在</h1>
  <p class="mt-1.5 text-[13px] text-ink-500">地址可能已变更，或者从未存在。</p>
  <a href="/" class="btn btn-secondary mt-5">返回首页</a>
</main>
