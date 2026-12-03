<script>
  // 登录页。
  import AuthShell from '../components/AuthShell.svelte';
  import Icon from '../components/Icon.svelte';
  import { api } from '../lib/api.js';
  import { applyUser } from '../lib/session.svelte.js';
  import { meta } from '../lib/meta.svelte.js';
  import { navigate, queryOf } from '../lib/router.svelte.js';

  let username = $state('');
  let password = $state('');
  let showPassword = $state(false);
  let submitting = $state(false);
  let error = $state('');

  /// 登录成功后回到 next 指定页，否则回首页。
  async function submit(event) {
    event.preventDefault();
    submitting = true;
    error = '';

    try {
      const data = await api.login({ username, password });
      applyUser(data.user);

      const next = queryOf().next;
      const safeNext = next && next.startsWith('/') && !next.startsWith('//') ? next : '/';
      navigate(safeNext, { replace: true });
    } catch (cause) {
      error = cause.message;
    } finally {
      submitting = false;
    }
  }
</script>

<AuthShell title="登录" subtitle="使用账号与口令进入 forge">
  <form class="space-y-4" onsubmit={submit}>
    <div>
      <label class="label" for="username">账号</label>
      <input
        id="username"
        class="input"
        bind:value={username}
        autocomplete="username"
        placeholder="用户名"
        required
      />
    </div>

    <div>
      <label class="label" for="password">口令</label>
      <div class="relative">
        <input
          id="password"
          class="input pr-10"
          type={showPassword ? 'text' : 'password'}
          bind:value={password}
          autocomplete="current-password"
          placeholder="口令"
          required
        />
        <button
          type="button"
          class="absolute right-1.5 top-1/2 grid h-7 w-7 -translate-y-1/2 place-items-center rounded text-ink-400 hover:bg-surface-hover hover:text-ink-700"
          onclick={() => (showPassword = !showPassword)}
          aria-label={showPassword ? '隐藏口令' : '显示口令'}
        >
          <Icon name="eye" size={15} />
        </button>
      </div>
    </div>

    {#if error}
      <p class="rounded-md bg-danger-soft px-3 py-2 text-[12.5px] text-danger">{error}</p>
    {/if}

    <button type="submit" class="btn btn-primary w-full" disabled={submitting}>
      {submitting ? '登录中…' : '登录'}
    </button>
  </form>

  {#snippet footer()}
    {#if !meta.loading && meta.registrationEnabled}
      还没有账号？
      <a href="/register" class="link font-medium">注册</a>
    {:else if !meta.loading}
      <span class="text-ink-400">站点已关闭注册</span>
    {/if}
  {/snippet}
</AuthShell>
