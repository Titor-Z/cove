<script>
  // 页面头：标题、说明与右侧操作，作为右侧面板的统一起点。
  let { title, description = '', actions } = $props();
</script>

<header class="border-b border-line-soft px-5 py-5 sm:px-7">
  <div class="flex flex-wrap items-start justify-between gap-3">
    <div class="min-w-0">
      <h1 class="text-[20px] font-semibold tracking-tight text-ink-900">{title}</h1>
      {#if description}
        <p class="mt-1 text-[13px] text-ink-500">{description}</p>
      {/if}
    </div>
    {#if actions}
      <div class="flex flex-wrap items-center gap-2">
        {@render actions()}
      </div>
    {/if}
  </div>
</header>
