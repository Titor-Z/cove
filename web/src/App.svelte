<script>
  // 应用根组件：路由分发、登录守卫与外壳选择。
  import AppShell from './components/AppShell.svelte';
  import Home from './pages/Home.svelte';
  import Login from './pages/Login.svelte';
  import Register from './pages/Register.svelte';
  import NewRepo from './pages/NewRepo.svelte';
  import Tokens from './pages/Tokens.svelte';
  import Admin from './pages/Admin.svelte';
  import Profile from './pages/Profile.svelte';
  import Project from './pages/Project.svelte';
  import NotFound from './pages/NotFound.svelte';
  import { onMount } from 'svelte';
  import { parseRoute, replace, router } from './lib/router.svelte.js';
  import { session } from './lib/session.svelte.js';
  import { loadMeta } from './lib/meta.svelte.js';

  // 当前路由描述。
  const route = $derived(parseRoute(router.path));

  // 认证页使用独立的居中布局，不渲染侧栏与内容面板。
  const isAuthPage = $derived(['login', 'register'].includes(route.name));

  // 需要登录的页面。
  const authPages = ['new', 'tokens', 'admin', 'profile'];

  onMount(loadMeta);

  $effect(() => {
    // 会话就绪后执行重定向：未登录访问受保护页，或已登录访问认证页。
    if (session.loading) return;

    if (authPages.includes(route.name) && !session.user) {
      replace(`/login?next=${encodeURIComponent(router.path)}`);
      return;
    }

    if (isAuthPage && session.user) {
      replace('/');
    }
  });
</script>

{#if isAuthPage}
  {#if route.name === 'login'}
    <Login />
  {:else}
    <Register />
  {/if}
{:else}
  <AppShell {route}>
    {#if route.name === 'home'}
      <Home />
    {:else if route.name === 'new'}
      {#if session.user}<NewRepo />{/if}
    {:else if route.name === 'tokens'}
      {#if session.user}<Tokens />{/if}
    {:else if route.name === 'admin'}
      {#if session.user?.is_admin}<Admin />{:else if !session.loading}<NotFound />{/if}
    {:else if route.name === 'profile'}
      {#if session.user}<Profile />{/if}
    {:else if route.name === 'project'}
      <Project
        owner={route.owner}
        repo={route.repo}
        view={route.view}
        path={route.path}
        ref={route.ref}
        tag={route.tag || ''}
        from={route.from || ''}
        to={route.to || ''}
        mergeBase={Boolean(route.mergeBase)}
      />
    {:else}
      <NotFound />
    {/if}
  </AppShell>
{/if}
