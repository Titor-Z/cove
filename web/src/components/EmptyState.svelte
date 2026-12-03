<script>
  // 空状态提示。
  import Icon from './Icon.svelte';

  let { icon = 'folder', title, description, children } = $props();
</script>

<div class="flex flex-col items-center justify-center rounded-xl border border-dashed border-line-hover bg-surface-soft px-6 py-14 text-center">
  <span class="mb-3 grid h-11 w-11 place-items-center rounded-full bg-surface-soft text-ink-400">
    <Icon name={icon} size={20} />
  </span>
  <p class="text-[14px] font-medium">{title}</p>
  {#if description}
    <p class="mt-1 max-w-md text-[13px] leading-relaxed text-ink-500">{description}</p>
  {/if}
  {#if children}
    <div class="mt-4">
      {@render children()}
    </div>
  {/if}
</div>
