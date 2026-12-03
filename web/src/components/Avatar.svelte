<script>
  // 统一头像组件：默认首字母、本地生成、上传图片。
  import { avatarColor, initials } from '../lib/format.js';

  let { user = null, size = 28, class: klass = '' } = $props();

  let avatar = $derived(user?.avatar ?? { kind: 'initials' });
  let label = $derived(user?.username ?? '');
  let generated = $state('');

  /// 从选项里取出可用的十六进制背景色。
  function backgroundColorOf(value) {
    const raw = Array.isArray(value) ? value[0] : value;
    return typeof raw === 'string' && /^[0-9a-fA-F]{3,8}$/.test(raw) ? `#${raw}` : '';
  }

  let source = $derived(
    avatar.kind === 'upload' ? avatar.url : avatar.kind === 'generated' ? generated : '',
  );
  let background = $derived(
    avatar.kind === 'upload'
      ? 'transparent'
      : avatar.kind === 'generated'
        ? backgroundColorOf(avatar.options?.backgroundColor) || avatarColor(label)
        : avatarColor(label),
  );
  let font = $derived(Math.max(9, Math.round(size * 0.36)));

  // 生成头像按需加载生成器模块，首次渲染前显示首字母。
  $effect(() => {
    if (avatar.kind !== 'generated') {
      generated = '';
      return;
    }

    const { style, seed, options } = avatar;
    let cancelled = false;
    import('../lib/avatar-generator.js')
      .then(({ renderAvatar }) => renderAvatar(style, seed, options ?? {}))
      .then((url) => {
        if (!cancelled) generated = url;
      });

    return () => {
      cancelled = true;
    };
  });
</script>

<span
  class="relative inline-grid shrink-0 place-items-center overflow-hidden rounded-full font-semibold text-white {klass}"
  style="width:{size}px;height:{size}px;background:{background}"
>
  {#if source}
    <img src={source} alt="{label} 的头像" class="h-full w-full object-cover" loading="lazy" />
  {:else}
    <span style="font-size:{font}px">{initials(label)}</span>
  {/if}
</span>
