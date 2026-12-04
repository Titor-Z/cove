<script>
  // 顶栏主题切换：在亮色与暗色之间直接切换，自动模式由资料页设置。
  import Icon from './Icon.svelte';
  import { session } from '../lib/session.svelte.js';
  import { applyLocal } from '../lib/theme.svelte.js';
  import { api } from '../lib/api.js';

  // 读取文档上实际生效的主题。
  function isDark() {
    return document.documentElement.dataset.theme === 'dark';
  }

  // 当前是否暗色。
  let dark = $state(isDark());

  // 同步图标状态。
  function sync() {
    dark = isDark();
  }

  $effect(() => {
    sync();
    const observer = new MutationObserver(sync);
    observer.observe(document.documentElement, {
      attributes: true,
      attributeFilter: ['data-theme'],
    });
    return () => observer.disconnect();
  });

  /// 切换到另一套明暗主题。
  async function toggle() {
    const next = dark ? 'light' : 'dark';
    applyLocal(next);
    sync();

    if (session.user) {
      try {
        await api.updateTheme({ theme: next });
        session.user.theme = next;
      } catch {
        // 网络失败时保留本地选择，不阻断浏览。
      }
    }
  }
</script>

<button
  type="button"
  class="grid h-8 w-8 place-items-center rounded-md text-ink-500 transition hover:bg-surface/60 hover:text-ink-900"
  onclick={toggle}
  title={dark ? '切换到亮色' : '切换到暗色'}
  aria-label={dark ? '切换到亮色' : '切换到暗色'}
>
  <Icon name={dark ? 'sun' : 'moon'} size={16} />
</button>
