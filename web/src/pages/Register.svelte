<script>
  // 注册页。
  import AuthShell from '../components/AuthShell.svelte';
  import Icon from '../components/Icon.svelte';
  import { api } from '../lib/api.js';
  import { applyUser } from '../lib/session.svelte.js';
  import { meta } from '../lib/meta.svelte.js';
  import { navigate } from '../lib/router.svelte.js';

  let username = $state('');
  let email = $state('');
  let password = $state('');
  let confirmPassword = $state('');
  let showPassword = $state(false);
  let submitting = $state(false);
  let error = $state('');

  /// 提交注册并自动登录。
  async function submit(event) {
    event.preventDefault();
    error = '';

    if (!meta.registrationEnabled) {
      error = '站点已关闭注册';
      return;
    }

    if (password !== confirmPassword) {
      error = '两次输入的口令不一致';
      return;
    }

    submitting = true;
    try {
      const data = await api.register({
        username,
        password,
        email: email.trim() || null,
      });
      applyUser(data.user);
      navigate('/', { replace: true });
    } catch (cause) {
      error = cause.message;
    } finally {
      submitting = false;
    }
  }
</script>

<AuthShell title="注册" subtitle="第一个注册的账号将成为管理员">
  {#if meta.loading}
    <p class="py-10 text-center text-[13px] text-ink-400">加载中…</p>
  {:else if !meta.registrationEnabled}
    <div class="space-y-4 rounded-lg border border-line-soft bg-surface-muted px-4 py-5 text-center">
      <span class="mx-auto grid h-10 w-10 place-items-center rounded-full bg-surface text-ink-400 shadow-sm">
        <Icon name="lock" size={18} />
      </span>
      <div>
        <p class="text-[14px] font-medium">当前站点已关闭注册</p>
        <p class="mt-1 text-[12.5px] text-ink-400">请联系管理员开通账号，或使用已有账号登录。</p>
      </div>
      <a href="/login" class="btn btn-secondary btn-sm">前往登录</a>
    </div>
  {:else}
  <form class="space-y-3.5" onsubmit={submit}>
    <div>
      <label class="label" for="username">账号</label>
      <input
        id="username"
        class="input"
        bind:value={username}
        autocomplete="username"
        placeholder="3–32 位小写字母、数字、- 或 _"
        required
      />
    </div>

    <div>
      <label class="label" for="email">邮箱 <span class="font-normal text-ink-400">可选</span></label>
      <input
        id="email"
        class="input"
        type="email"
        bind:value={email}
        autocomplete="email"
        placeholder="you@example.com"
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
          autocomplete="new-password"
          placeholder="至少 8 个字符"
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

    <div>
      <label class="label" for="confirm">确认口令</label>
      <input
        id="confirm"
        class="input"
        type={showPassword ? 'text' : 'password'}
        bind:value={confirmPassword}
        autocomplete="new-password"
        placeholder="再次输入口令"
        required
      />
    </div>

    {#if error}
      <p class="rounded-md bg-danger-soft px-3 py-2 text-[12.5px] text-danger">{error}</p>
    {/if}

    <button type="submit" class="btn btn-primary w-full" disabled={submitting}>
      {submitting ? '注册中…' : '创建账号'}
    </button>
  </form>
  {/if}

  {#snippet footer()}
    已有账号？
    <a href="/login" class="link font-medium">登录</a>
  {/snippet}
</AuthShell>
