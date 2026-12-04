<script>
  // 通用弹窗：使用原生 <dialog> 与 showModal()，遮罩由顶层绘制，覆盖整个视口。
  import Icon from './Icon.svelte';

  let { open = false, title = '', onclose = () => {}, children } = $props();

  // 原生 dialog 节点。
  let dialog = $state(null);

  // 同步 open 与原生 dialog 的打开状态。
  $effect(() => {
    if (!dialog) return;
    if (open && !dialog.open) dialog.showModal();
    if (!open && dialog.open) dialog.close();
  });

  /// Esc 关闭交给外层维护状态，避免原生关闭与 open 不同步。
  function handleCancel(event) {
    event.preventDefault();
    onclose();
  }
</script>

<dialog
  bind:this={dialog}
  class="app-dialog"
  aria-label={title}
  oncancel={handleCancel}
>
  <div class="flex items-center justify-between border-b border-line-soft px-5 py-3.5">
    <h2 class="text-[15px] font-semibold">{title}</h2>
    <button type="button" class="btn btn-ghost btn-sm -mr-2 px-2" onclick={onclose} aria-label="关闭">
      <Icon name="x" size={16} />
    </button>
  </div>
  <div class="max-h-[calc(100vh-12rem)] overflow-y-auto px-5 py-4">
    {@render children?.()}
  </div>
</dialog>
