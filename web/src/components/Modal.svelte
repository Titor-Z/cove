<script>
  // 通用弹窗。点击遮罩或按 Esc 关闭。
  import Icon from './Icon.svelte';

  let { open = false, title = '', onclose = () => {}, children } = $props();

  /// 处理 Esc 关闭。
  function onKeydown(event) {
    if (event.key === 'Escape' && open) onclose();
  }
</script>

<svelte:window onkeydown={onKeydown} />

{#if open}
  <div class="fixed inset-0 z-50 overflow-y-auto p-4">
    <button
      type="button"
      class="fixed inset-0 cursor-default bg-overlay/45 backdrop-blur-[2px]"
      onclick={onclose}
      aria-label="关闭弹窗"
      tabindex="-1"
    ></button>

    <div
      class="relative mx-auto mt-[10vh] w-full max-w-md rounded-xl border border-line-soft bg-surface shadow-2xl"
      role="dialog"
      aria-modal="true"
      aria-label={title}
      tabindex="-1"
    >
      <div class="flex items-center justify-between border-b border-line-soft px-5 py-3.5">
        <h2 class="text-[15px] font-semibold">{title}</h2>
        <button type="button" class="btn btn-ghost btn-sm -mr-2 px-2" onclick={onclose} aria-label="关闭">
          <Icon name="x" size={16} />
        </button>
      </div>
      <div class="px-5 py-4">
        {@render children?.()}
      </div>
    </div>
  </div>
{/if}
