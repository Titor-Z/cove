<script>
  // 应用外壳：外层底色承载顶栏与左侧导航，右侧是高度固定的白色圆角内容面板。
  import TopBar from './TopBar.svelte';
  import Sidebar from './Sidebar.svelte';
  import { ui } from '../lib/ui.svelte.js';

  let { route, children } = $props();

  // 面板内部滚动容器。
  let scroller = $state(null);

  // 切换路由时回到面板顶部，避免沿用上一页的滚动位置。
  $effect(() => {
    `${route.name}:${route.owner || ''}:${route.repo || ''}:${route.view || ''}:${route.path || ''}:${route.ref || ''}`;
    if (scroller) scroller.scrollTop = 0;
  });
</script>

<div class="flex h-screen flex-col overflow-hidden bg-shell">
  <TopBar {route} />

  <aside
    class="fixed bottom-0 left-0 top-14 z-30 hidden overflow-hidden transition-[width] duration-200 lg:block {ui.sidebarCollapsed
      ? 'w-[52px]'
      : 'w-[248px]'}"
  >
    <Sidebar {route} compact={ui.sidebarCollapsed} />
  </aside>

  <main
    class="min-h-0 flex-1 overflow-hidden transition-[padding] duration-200 lg:py-2 lg:pr-2 {ui.sidebarCollapsed
      ? 'lg:pl-[52px]'
      : 'lg:pl-[256px]'}"
  >
    <div
      class="h-full overflow-hidden bg-surface shadow-panel lg:ml-0 lg:rounded-xl lg:border lg:border-line-soft"
    >
      <div class="h-full overflow-y-auto" bind:this={scroller}>
        {@render children?.()}
      </div>
    </div>
  </main>
</div>
