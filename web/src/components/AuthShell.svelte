<script>
  // 认证页外壳：居中卡片 + 品牌标识。
  import Icon from './Icon.svelte';

  let { title, subtitle, children, footer } = $props();
</script>

<div class="flex min-h-[calc(100vh-3.5rem)] items-center justify-center px-4 py-12">
  <div class="w-full max-w-[400px] rise">
    <div class="mb-6 flex flex-col items-center text-center">
      <span class="mb-3 grid h-11 w-11 place-items-center rounded-xl bg-brand-500 text-[20px] font-black text-white shadow-sm">
        F
      </span>
      <h1 class="text-[22px] font-semibold tracking-tight">{title}</h1>
      {#if subtitle}
        <p class="mt-1.5 text-[13px] text-ink-500">{subtitle}</p>
      {/if}
    </div>

    <div class="card p-6">
      {@render children?.()}
    </div>

    {#if footer}
      <div class="mt-4 text-center text-[13px] text-ink-500">
        {@render footer()}
      </div>
    {/if}
  </div>
</div>
