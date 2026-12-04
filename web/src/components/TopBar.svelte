<script>
  // 顶栏：透明底色覆盖在外层，左侧品牌、中间搜索、右侧主操作与账号。
  import Icon from './Icon.svelte';
  import Avatar from './Avatar.svelte';
  import Brand from './Brand.svelte';
  import SearchBar from './SearchBar.svelte';
  import Sidebar from './Sidebar.svelte';
  import ThemeSwitch from './ThemeSwitch.svelte';
  import { session, signOut } from '../lib/session.svelte.js';
  import { meta } from '../lib/meta.svelte.js';
  import { navigate, router } from '../lib/router.svelte.js';

  let { route } = $props();

  let menuOpen = $state(false);
  let drawerOpen = $state(false);

  // 路由变化时关闭移动端抽屉。
  $effect(() => {
    router.path;
    drawerOpen = false;
  });

  /// 注销并回到首页。
  async function handleSignOut() {
    menuOpen = false;
    await signOut();
    navigate('/');
  }

  /// 点击菜单外部时收起账号菜单。
  function handleWindowClick(event) {
    if (menuOpen && !event.target.closest('[data-user-menu]')) {
      menuOpen = false;
    }
  }
</script>

<svelte:window onclick={handleWindowClick} />

<header class="sticky top-0 z-40 h-14 bg-shell/90 backdrop-blur">
  <div class="flex h-full items-center gap-2 px-3">
    <button
      type="button"
      class="grid h-8 w-8 shrink-0 place-items-center rounded-md text-ink-500 transition hover:bg-surface/60 hover:text-ink-900 lg:hidden"
      onclick={() => (drawerOpen = true)}
      aria-label="打开导航"
    >
      <Icon name="menu" size={17} />
    </button>

    <div class="shrink-0 lg:w-[221px]">
      <Brand size={26} />
    </div>

    <div class="flex min-w-0 flex-1 justify-center px-2">
      <SearchBar />
    </div>

    <div class="flex shrink-0 items-center gap-1">
      {#if session.loading}
        <div class="h-8 w-20 animate-pulse rounded-md bg-surface/70"></div>
      {:else if session.user}
        <a href="/new" class="btn btn-primary btn-sm mr-1 hidden sm:inline-flex">
          <Icon name="plus" size={13} />
          新建项目
        </a>
        <ThemeSwitch />
        <div class="relative" data-user-menu>
          <button
            type="button"
            class="flex items-center gap-2 rounded-full py-1 pl-1 pr-2 transition hover:bg-surface/60"
            onclick={() => (menuOpen = !menuOpen)}
            aria-haspopup="menu"
            aria-expanded={menuOpen}
          >
            <Avatar user={session.user} size={26} />
            <span class="hidden max-w-[9rem] truncate text-[12.5px] text-ink-700 sm:block">
              {session.user.username}
            </span>
            <Icon name="chevron-down" size={12} class="text-ink-400" />
          </button>

          {#if menuOpen}
            <div
              class="absolute right-0 top-[calc(100%+8px)] w-56 overflow-hidden rounded-lg border border-line bg-surface py-1 text-ink-900 shadow-xl"
              role="menu"
            >
              <div class="border-b border-line-soft px-3.5 py-2.5">
                <p class="truncate text-[13px] font-semibold">{session.user.username}</p>
                <p class="truncate text-[11px] text-ink-400">{session.user.email || '未设置邮箱'}</p>
              </div>
              <a
                href="/profile"
                class="flex items-center gap-2.5 px-3.5 py-2 text-[13px] hover:bg-surface-hover"
                onclick={() => (menuOpen = false)}
              >
                <Icon name="user" size={15} class="text-ink-400" /> 个人资料
              </a>
              <a
                href="/tokens"
                class="flex items-center gap-2.5 px-3.5 py-2 text-[13px] hover:bg-surface-hover"
                onclick={() => (menuOpen = false)}
              >
                <Icon name="key" size={15} class="text-ink-400" /> 令牌
              </a>
              {#if session.user.is_admin}
                <a
                  href="/admin"
                  class="flex items-center gap-2.5 px-3.5 py-2 text-[13px] hover:bg-surface-hover"
                  onclick={() => (menuOpen = false)}
                >
                  <Icon name="shield" size={15} class="text-ink-400" /> 管理后台
                </a>
              {/if}
              <button
                type="button"
                class="flex w-full items-center gap-2.5 px-3.5 py-2 text-left text-[13px] hover:bg-surface-hover"
                onclick={handleSignOut}
              >
                <Icon name="logout" size={15} class="text-ink-400" /> 退出登录
              </button>
            </div>
          {/if}
        </div>
      {:else}
        <a href="/login" class="rounded-md px-2.5 py-1.5 text-[12.5px] text-ink-600 hover:text-ink-900">
          登录
        </a>
        {#if !meta.loading && meta.registrationEnabled}
          <a href="/register" class="btn btn-primary btn-sm">注册</a>
        {/if}
      {/if}
    </div>
  </div>
</header>

{#if drawerOpen}
  <div class="fixed inset-0 z-50 lg:hidden">
    <button
      type="button"
      class="absolute inset-0 cursor-default bg-overlay/40 backdrop-blur-[1px]"
      onclick={() => (drawerOpen = false)}
      aria-label="关闭导航"
      tabindex="-1"
    ></button>
    <div
      class="absolute inset-y-0 left-0 flex w-[280px] flex-col rounded-r-xl border-r border-line-soft bg-shell shadow-2xl"
    >
      <div class="flex h-14 shrink-0 items-center justify-between px-3">
        <Brand size={26} />
        <button
          type="button"
          class="grid h-8 w-8 place-items-center rounded-md text-ink-500 hover:bg-surface/60 hover:text-ink-900"
          onclick={() => (drawerOpen = false)}
          aria-label="关闭导航"
        >
          <Icon name="x" size={16} />
        </button>
      </div>
      <div class="min-h-0 flex-1 overflow-y-auto">
        <Sidebar {route} compact={false} toggle={false} />
      </div>
    </div>
  </div>
{/if}
