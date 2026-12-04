<script>
  // 认证页外壳：外层底色 + 居中白色面板。
  import Brand from './Brand.svelte';

  let { title, subtitle, children, footer } = $props();
</script>

<div class="flex min-h-screen flex-col bg-shell px-4 py-8">
  <div class="mx-auto w-full max-w-[960px]">
    <Brand />
  </div>

  <div class="flex flex-1 items-center justify-center py-10">
    <div class="w-full max-w-[400px]">
      <div class="mb-5 text-center">
        <h1 class="text-[22px] font-semibold tracking-tight">{title}</h1>
        {#if subtitle}
          <p class="mt-1.5 text-[13px] text-ink-500">{subtitle}</p>
        {/if}
      </div>

      <div class="rounded-xl border border-line-soft bg-surface p-6 shadow-panel">
        {@render children?.()}
      </div>

      {#if footer}
        <div class="mt-4 text-center text-[13px] text-ink-500">
          {@render footer()}
        </div>
      {/if}
    </div>
  </div>
</div>
