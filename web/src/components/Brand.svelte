<script>
  // 品牌标识：展开态使用 COVE 横版标志（矢量字标随主题变色），收起态只留方形标记。
  let { compact = false, size = 28 } = $props();
</script>

<a href="/" class="flex items-center gap-2.5 text-ink-900" aria-label="COVE 首页">
  {#if compact}
    <img src="/icon.svg" alt="COVE" class="shrink-0" style="width:{size}px;height:{size}px" />
  {:else}
    <svg
      viewBox="0 0 288 96"
      role="img"
      aria-label="COVE"
      style="height:{size}px;width:{size * 3}px"
      class="shrink-0"
    >
      <path fill="currentColor" d="M8 8H27.6A82 82 0 0 0 88 71.5V88H8Z" />
      <circle cx="76" cy="26" r="12" fill="var(--color-brand-500)" />
      <g transform="translate(112 26)" fill="currentColor">
        <rect x="0" y="0" width="36" height="11" />
        <rect x="0" y="33" width="36" height="11" />
        <rect x="0" y="0" width="11" height="44" />
        <g transform="translate(45 0)">
          <rect x="0" y="0" width="36" height="11" />
          <rect x="0" y="33" width="36" height="11" />
          <rect x="0" y="0" width="11" height="44" />
          <rect x="25" y="0" width="11" height="44" />
        </g>
        <g transform="translate(90 0)">
          <path d="M0 0H11L18 29L25 0H36L22 44H14Z" />
        </g>
        <g transform="translate(135 0)">
          <rect x="0" y="0" width="11" height="44" />
          <rect x="0" y="0" width="30" height="11" />
          <rect x="0" y="16" width="26" height="11" />
          <rect x="0" y="33" width="30" height="11" />
        </g>
      </g>
    </svg>
  {/if}
</a>
