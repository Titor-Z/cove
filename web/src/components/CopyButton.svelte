<script>
  // 复制按钮：点击后短暂显示成功状态。
  import Icon from './Icon.svelte';

  let { value = '', label = '复制', compact = false } = $props();
  let copied = $state(false);
  let timer = 0;

  /// 写入剪贴板，并给出视觉反馈。
  async function copy() {
    const text = String(value ?? '');
    try {
      if (navigator.clipboard?.writeText) {
        await navigator.clipboard.writeText(text);
      } else {
        fallbackCopy(text);
      }
    } catch {
      fallbackCopy(text);
    }

    copied = true;
    clearTimeout(timer);
    timer = setTimeout(() => (copied = false), 1600);
  }

  /// 在不支持 Clipboard API 的环境下使用隐藏 textarea。
  function fallbackCopy(text) {
    const area = document.createElement('textarea');
    area.value = text;
    area.style.position = 'fixed';
    area.style.opacity = '0';
    document.body.appendChild(area);
    area.select();
    document.execCommand('copy');
    area.remove();
  }
</script>

<button
  type="button"
  class="btn btn-secondary btn-sm"
  onclick={copy}
  title={label}
  aria-label={label}
>
  <Icon name={copied ? 'check' : 'copy'} size={14} class={copied ? 'text-success' : ''} />
  {#if !compact}<span>{copied ? '已复制' : label}</span>{/if}
</button>
