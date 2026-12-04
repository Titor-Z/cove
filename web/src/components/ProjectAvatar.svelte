<script>
  // 项目标识：优先显示自定义 LOGO，没有时使用默认的 forge 项目图标。
  import Icon from './Icon.svelte';

  let { repository, size = 48 } = $props();

  // 自定义 LOGO 地址，加载失败后回落到默认图标。
  const source = $derived((repository.logo_url || repository.avatar_url || '').trim());

  // 记录加载失败的地址，避免反复请求同一张坏图。
  let failed = $state('');

  // 是否展示自定义 LOGO。
  const showImage = $derived(Boolean(source) && source !== failed);

  // 项目标识的无障碍名称。
  const label = $derived(`${repository.name || '项目'} 标志`);
</script>

{#if showImage}
  <img
    src={source}
    alt={label}
    class="shrink-0 rounded-lg border border-line-soft object-cover"
    style="width:{size}px;height:{size}px"
    loading="lazy"
    onerror={() => (failed = source)}
  />
{:else}
  <span
    class="grid shrink-0 place-items-center rounded-lg bg-gradient-to-br from-brand-500 to-brand-700 text-white shadow-sm ring-1 ring-inset ring-white/15"
    style="width:{size}px;height:{size}px"
    title={label}
    aria-hidden="true"
  >
    <Icon name="branch" size={Math.round(size * 0.46)} strokeWidth={2} />
  </span>
{/if}
