<script>
  // 品牌标识：蓝色方块内放一条分支符号，与 GitLab 的图标式导航保持一致。
  import Icon from './Icon.svelte';

  let { compact = false, size = 28 } = $props();
</script>

<a href="/" class="flex items-center gap-2.5" aria-label="forge 首页">
  <span
    class="grid shrink-0 place-items-center rounded-md bg-brand-500 text-white"
    style="width:{size}px;height:{size}px"
  >
    <Icon name="branch" size={Math.round(size * 0.58)} strokeWidth={2} />
  </span>
  {#if !compact}
    <span class="text-[15px] font-semibold tracking-tight text-ink-900">forge</span>
  {/if}
</a>
