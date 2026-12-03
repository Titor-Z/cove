<script>
  // 顶部全局导航栏。
  import Icon from './Icon.svelte';
  import Avatar from './Avatar.svelte';
  import ThemeSwitch from './ThemeSwitch.svelte';
  import { session, signOut } from '../lib/session.svelte.js';
  import { meta } from '../lib/meta.svelte.js';
  import { navigate } from '../lib/router.svelte.js';

  let menuOpen = $state(false);

  /// 注销并回到首页。
  async function handleSignOut() {
    menuOpen = false;
    await signOut();
    navigate('/');
  }

  /// 点击菜单外部时收起。
  function handleWindowClick(event) {
    if (menuOpen && !event.target.closest('[data-user-menu]')) {
      menuOpen = false;
    }
  }
</script>

<svelte:window onclick={handleWindowClick} />

<header class="sticky top-0 z-40 h-14 bg-topbar text-white">
  <div class="mx-auto flex h-full max-w-[1400px] items-center gap-5 px-4 sm:px-6">
    <a href="/" class="flex items-center gap-2.5" aria-label="forge 首页">
      <span class="grid h-7 w-7 place-items-center rounded-[7px] bg-brand-500 text-[15px] font-black">
        F
      </span>
      <span class="text-[15px] font-semibold tracking-wide">forge</span>
    </a>

    <nav class="hidden items-center gap-0.5 text-[13px] sm:flex">
      <a href="/" class="rounded-md px-3 py-1.5 text-white/65 transition hover:bg-white/10 hover:text-white">
        项目
      </a>
      {#if session.user}
        <a
          href="/tokens"
          class="rounded-md px-3 py-1.5 text-white/65 transition hover:bg-white/10 hover:text-white"
        >
          访问令牌
        </a>
        {#if session.user.is_admin}
          <a
            href="/admin"
            class="rounded-md px-3 py-1.5 text-white/65 transition hover:bg-white/10 hover:text-white"
          >
            管理后台
          </a>
        {/if}
      {/if}
    </nav>

    <div class="ml-auto flex items-center gap-2">
      <ThemeSwitch />
      {#if session.loading}
        <div class="h-8 w-24 animate-pulse rounded-md bg-white/10"></div>
      {:else if session.user}
        <div class="relative" data-user-menu>
          <button
            type="button"
            class="flex items-center gap-2 rounded-full py-1 pl-1 pr-2.5 transition hover:bg-white/10"
            onclick={() => (menuOpen = !menuOpen)}
            aria-haspopup="menu"
            aria-expanded={menuOpen}
          >
            <Avatar user={session.user} size={28} />
            <span class="hidden max-w-[10rem] truncate text-[13px] text-white/85 sm:block">
              {session.user.username}
            </span>
            <Icon name="chevron-down" size={13} class="text-white/50" />
          </button>

          {#if menuOpen}
            <div
              class="absolute right-0 top-[calc(100%+8px)] w-52 overflow-hidden rounded-lg border border-line-soft bg-surface py-1 text-ink-900 shadow-xl"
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
                <Icon name="key" size={15} class="text-ink-400" /> 访问令牌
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
        <a href="/login" class="rounded-md px-3 py-1.5 text-[13px] text-white/75 hover:text-white">
          登录
        </a>
        {#if !meta.loading && meta.registrationEnabled}
          <a href="/register" class="btn btn-primary btn-sm">注册</a>
        {/if}
      {/if}
    </div>
  </div>
</header>
