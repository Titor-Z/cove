<script>
  // 管理后台：实例概览、用户状态、全部仓库与审计日志。
  import { onMount } from 'svelte';
  import Icon from '../components/Icon.svelte';
  import Avatar from '../components/Avatar.svelte';
  import Modal from '../components/Modal.svelte';
  import { api } from '../lib/api.js';
  import { session } from '../lib/session.svelte.js';
  import { meta } from '../lib/meta.svelte.js';
  import { relativeTime } from '../lib/format.js';

  let overview = $state(null);
  let users = $state([]);
  let repos = $state([]);
  let audit = $state([]);
  let loading = $state(true);
  let refreshing = $state(false);
  let error = $state('');
  let notice = $state('');

  // 系统设置表单与已保存值。
  let registrationEnabled = $state(true);
  let defaultVisibility = $state('private');
  let savedRegistration = $state(true);
  let savedVisibility = $state('private');
  let savingSettings = $state(false);

  // 待确认的用户操作。
  let pendingUser = $state(null);
  // 待确认的仓库删除。
  let pendingRepo = $state(null);
  let confirmName = $state('');
  let working = $state(false);

  // 设置是否有未保存修改。
  const settingsDirty = $derived(
    registrationEnabled !== savedRegistration || defaultVisibility !== savedVisibility,
  );

  // 审计动作的中文标签。
  const auditLabels = {
    'user.promote': '设为管理员',
    'user.demote': '取消管理员',
    'user.disable': '禁用用户',
    'user.enable': '启用用户',
    'repo.delete': '删除仓库',
    'settings.update': '系统设置',
  };

  // 删除确认是否匹配完整仓库路径。
  const canDelete = $derived(
    Boolean(pendingRepo && confirmName.trim() === `${pendingRepo.owner}/${pendingRepo.name}`),
  );

  /// 判断是否为当前登录管理员。
  function isSelf(user) {
    return user.id === session.user?.id;
  }

  /// 用户操作对应的确认标题。
  function userModalTitle(action) {
    switch (action) {
      case 'promote':
        return '设为管理员';
      case 'demote':
        return '取消管理员';
      case 'disable':
        return '禁用账号';
      default:
        return '启用账号';
    }
  }

  /// 用户操作对应的确认按钮文案。
  function userModalConfirm(action) {
    switch (action) {
      case 'promote':
        return '设为管理员';
      case 'demote':
        return '取消管理员';
      case 'disable':
        return '禁用账号';
      default:
        return '启用账号';
    }
  }

  /// 审计动作对应的图标。
  function auditIcon(action) {
    if (action.startsWith('repo.')) return 'trash';
    if (action.startsWith('settings.')) return 'settings';
    return 'shield';
  }

  /// 加载全部管理数据。
  async function load() {
    const initial = overview === null;
    if (initial) {
      loading = true;
    } else {
      refreshing = true;
    }
    error = '';

    try {
      const [nextOverview, nextSettings, nextUsers, nextRepos, nextAudit] = await Promise.all([
        api.adminOverview(),
        api.adminSettings(),
        api.adminUsers(),
        api.adminRepos(),
        api.adminAudit(50),
      ]);
      overview = nextOverview;
      registrationEnabled = nextSettings.registration_enabled;
      savedRegistration = nextSettings.registration_enabled;
      defaultVisibility = nextSettings.default_visibility;
      savedVisibility = nextSettings.default_visibility;
      users = nextUsers;
      repos = nextRepos;
      audit = nextAudit;
    } catch (cause) {
      error = cause.message;
    } finally {
      loading = false;
      refreshing = false;
    }
  }

  /// 保存系统设置。
  async function saveSettings() {
    savingSettings = true;
    error = '';

    try {
      const updated = await api.adminUpdateSettings({
        registration_enabled: registrationEnabled,
        default_visibility: defaultVisibility,
      });
      registrationEnabled = updated.registration_enabled;
      savedRegistration = updated.registration_enabled;
      defaultVisibility = updated.default_visibility;
      savedVisibility = updated.default_visibility;
      meta.registrationEnabled = updated.registration_enabled;
      meta.defaultVisibility = updated.default_visibility;
      notice = '系统设置已保存';
      clearNoticeLater();
    } catch (cause) {
      error = cause.message;
    } finally {
      savingSettings = false;
    }
  }

  /// 打开用户操作的确认框。
  function askUser(user, action) {
    pendingUser = { user, action };
    error = '';
  }

  /// 执行用户状态变更。
  async function applyUserAction() {
    if (!pendingUser) return;
    const { user, action } = pendingUser;
    const payload = switchPayload(action);

    working = true;
    error = '';

    try {
      await api.adminUpdateUser(user.id, payload);
      notice = `${userModalConfirm(action)}：${user.username}`;
      pendingUser = null;
      await load();
      clearNoticeLater();
    } catch (cause) {
      error = cause.message;
    } finally {
      working = false;
    }
  }

  /// 把动作映射为接口请求体。
  function switchPayload(action) {
    switch (action) {
      case 'promote':
        return { is_admin: true };
      case 'demote':
        return { is_admin: false };
      case 'disable':
        return { is_disabled: true };
      default:
        return { is_disabled: false };
    }
  }

  /// 打开仓库删除确认框。
  function askRepo(repo) {
    pendingRepo = repo;
    confirmName = '';
    error = '';
  }

  /// 关闭仓库删除确认框。
  function closeRepo() {
    pendingRepo = null;
    confirmName = '';
  }

  /// 执行仓库删除。
  async function removeRepo() {
    if (!canDelete || !pendingRepo) return;
    working = true;
    error = '';

    try {
      const target = `${pendingRepo.owner}/${pendingRepo.name}`;
      await api.adminDeleteRepo(pendingRepo.owner, pendingRepo.name);
      notice = `已删除仓库 ${target}`;
      closeRepo();
      await load();
      clearNoticeLater();
    } catch (cause) {
      error = cause.message;
    } finally {
      working = false;
    }
  }

  /// 三秒后清除操作提示。
  function clearNoticeLater() {
    setTimeout(() => (notice = ''), 3000);
  }

  onMount(load);
</script>

<main class="mx-auto max-w-[1200px] px-4 py-8 sm:px-6">
  <div class="rise">
    <div class="flex flex-wrap items-end justify-between gap-3">
      <div>
        <h1 class="text-[22px] font-semibold tracking-tight">管理后台</h1>
        <p class="mt-1 text-[13px] text-ink-500">管理实例内的账号与仓库。</p>
      </div>
      <button type="button" class="btn btn-secondary btn-sm" onclick={load} disabled={refreshing}>
        <Icon name="history" size={14} />
        {refreshing ? '刷新中…' : '刷新'}
      </button>
    </div>

    {#if error}
      <p class="mt-4 rounded-md bg-danger-soft px-3 py-2 text-[12.5px] text-danger">{error}</p>
    {/if}
    {#if notice}
      <p class="mt-4 flex items-center gap-1.5 rounded-md bg-success-soft px-3 py-2 text-[12.5px] text-success-strong">
        <Icon name="check" size={13} />
        {notice}
      </p>
    {/if}

    {#if loading}
      <div class="mt-5 grid gap-3 sm:grid-cols-2 lg:grid-cols-4">
        {#each Array(4) as _, index (index)}
          <div class="card space-y-3 p-4">
            <div class="h-3 w-16 animate-pulse rounded bg-surface-strong"></div>
            <div class="h-7 w-20 animate-pulse rounded bg-surface-strong"></div>
          </div>
        {/each}
      </div>
      <div class="card mt-4 h-64 animate-pulse bg-surface-muted"></div>
    {:else if overview}
      <section class="mt-5 grid gap-3 sm:grid-cols-2 lg:grid-cols-4">
        <div class="card p-4">
          <div class="flex items-center gap-1.5 text-[12px] text-ink-400">
            <Icon name="users" size={14} /> 用户
          </div>
          <p class="mt-1.5 text-[24px] font-semibold tracking-tight">{overview.users}</p>
          <p class="mt-0.5 text-[11.5px] text-ink-400">
            {overview.admins} 位管理员 · {overview.disabled_users} 位已禁用
          </p>
        </div>
        <div class="card p-4">
          <div class="flex items-center gap-1.5 text-[12px] text-ink-400">
            <Icon name="folder" size={14} /> 仓库
          </div>
          <p class="mt-1.5 text-[24px] font-semibold tracking-tight">{overview.repositories}</p>
          <p class="mt-0.5 text-[11.5px] text-ink-400">
            {overview.public_repositories} 公开 · {overview.private_repositories} 私有
          </p>
        </div>
        <div class="card p-4">
          <div class="flex items-center gap-1.5 text-[12px] text-ink-400">
            <Icon name="key" size={14} /> 访问令牌
          </div>
          <p class="mt-1.5 text-[24px] font-semibold tracking-tight">{overview.tokens}</p>
          <p class="mt-0.5 text-[11.5px] text-ink-400">全部用户累计</p>
        </div>
        <div class="card p-4">
          <div class="flex items-center gap-1.5 text-[12px] text-ink-400">
            <Icon name="shield" size={14} /> 管理员
          </div>
          <p class="mt-1.5 text-[24px] font-semibold tracking-tight">{overview.admins}</p>
          <p class="mt-0.5 text-[11.5px] text-ink-400">实例级管理权限</p>
        </div>
      </section>

      <section class="card mt-4 overflow-hidden">
        <div class="flex items-center justify-between border-b border-line-soft px-5 py-3">
          <h2 class="text-[14px] font-semibold">系统设置</h2>
          <button
            type="button"
            class="btn btn-primary btn-sm"
            disabled={!settingsDirty || savingSettings}
            onclick={saveSettings}
          >
            {savingSettings ? '保存中…' : '保存设置'}
          </button>
        </div>

        <div class="divide-y divide-line-faint">
          <div class="flex items-center gap-4 px-4 py-4 sm:px-5">
            <div class="min-w-0 flex-1">
              <p class="text-[13px] font-medium">开放注册</p>
              <p class="mt-0.5 text-[11.5px] text-ink-400">
                关闭后新用户无法注册，已有账号、会话与令牌不受影响。
              </p>
            </div>
            <button
              type="button"
              role="switch"
              aria-checked={registrationEnabled}
              aria-label="开放注册"
              class="relative h-6 w-11 shrink-0 rounded-full transition {registrationEnabled
                ? 'bg-brand-500'
                : 'bg-line-strong'}"
              onclick={() => (registrationEnabled = !registrationEnabled)}
            >
              <span
                class="absolute top-0.5 h-5 w-5 rounded-full bg-surface shadow transition-all {registrationEnabled
                  ? 'left-[22px]'
                  : 'left-0.5'}"
              ></span>
            </button>
          </div>

          <div class="flex flex-wrap items-center gap-3 px-4 py-4 sm:px-5">
            <div class="min-w-0 flex-1">
              <p class="text-[13px] font-medium">默认仓库可见性</p>
              <p class="mt-0.5 text-[11.5px] text-ink-400">
                新建仓库页默认选中的可见性，用户仍可自行修改。
              </p>
            </div>
            <div class="flex gap-1.5">
              <button
                type="button"
                class="btn btn-sm {defaultVisibility === 'private' ? 'btn-primary' : 'btn-secondary'}"
                onclick={() => (defaultVisibility = 'private')}
              >
                <Icon name="lock" size={12} /> 私有
              </button>
              <button
                type="button"
                class="btn btn-sm {defaultVisibility === 'public' ? 'btn-primary' : 'btn-secondary'}"
                onclick={() => (defaultVisibility = 'public')}
              >
                <Icon name="globe" size={12} /> 公开
              </button>
            </div>
          </div>
        </div>
      </section>

      <section class="card mt-4 overflow-hidden">
        <div class="flex items-center justify-between border-b border-line-soft px-5 py-3">
          <h2 class="text-[14px] font-semibold">用户</h2>
          <span class="text-[12px] text-ink-400">{users.length} 个</span>
        </div>

        <div class="divide-y divide-line-faint">
          {#each users as user (user.id)}
            <div class="flex flex-wrap items-center gap-3 px-4 py-3 sm:px-5">
              <Avatar user={user} size={32} />

              <div class="min-w-0 flex-1">
                <div class="flex flex-wrap items-center gap-1.5">
                  <span class="truncate text-[13px] font-medium">{user.username}</span>
                  {#if user.is_admin}
                    <span class="badge border-brand-200 bg-brand-50 text-brand-700">
                      <Icon name="shield" size={9} /> 管理员
                    </span>
                  {/if}
                  {#if user.is_disabled}
                    <span class="badge border-danger-line bg-danger-soft text-danger">已禁用</span>
                  {/if}
                  {#if isSelf(user)}
                    <span class="badge">我</span>
                  {/if}
                </div>
                <p class="mt-0.5 truncate text-[11.5px] text-ink-400">
                  {user.email || '未设置邮箱'} · {user.repository_count} 个仓库 · 注册于 {relativeTime(user.created_at)}
                </p>
              </div>

              <div class="flex shrink-0 gap-1.5">
                <button
                  type="button"
                  class="btn btn-secondary btn-sm"
                  disabled={isSelf(user)}
                  onclick={() => askUser(user, user.is_admin ? 'demote' : 'promote')}
                  aria-label={`${user.is_admin ? '取消管理员' : '设为管理员'} ${user.username}`}
                >
                  <Icon name="shield" size={13} />
                  {user.is_admin ? '取消管理员' : '设为管理员'}
                </button>
                <button
                  type="button"
                  class="btn btn-sm {user.is_disabled
                    ? 'btn-secondary'
                    : 'btn-secondary text-danger hover:text-danger-strong'}"
                  disabled={isSelf(user)}
                  onclick={() => askUser(user, user.is_disabled ? 'enable' : 'disable')}
                  aria-label={`${user.is_disabled ? '启用' : '禁用'}用户 ${user.username}`}
                >
                  <Icon name="power" size={13} />
                  {user.is_disabled ? '启用' : '禁用'}
                </button>
              </div>
            </div>
          {/each}
        </div>
      </section>

      <section class="card mt-4 overflow-hidden">
        <div class="flex items-center justify-between border-b border-line-soft px-5 py-3">
          <h2 class="text-[14px] font-semibold">仓库</h2>
          <span class="text-[12px] text-ink-400">{repos.length} 个</span>
        </div>

        {#if repos.length === 0}
          <div class="px-5 py-10 text-center text-[13px] text-ink-400">还没有仓库</div>
        {:else}
          <div class="divide-y divide-line-faint">
            {#each repos as repo (repo.id)}
              <div class="flex flex-wrap items-center gap-3 px-4 py-3 sm:px-5">
                <Icon name="folder" size={16} class="shrink-0 text-ink-400" />

                <div class="min-w-0 flex-1">
                  <div class="flex flex-wrap items-center gap-1.5">
                    <a
                      href={repo.web_path}
                      class="truncate text-[13px] hover:text-brand-700"
                    >
                      <span class="text-ink-400">{repo.owner} /</span>
                      <span class="font-medium">{repo.name}</span>
                    </a>
                    <span class="badge">
                      <Icon name={repo.visibility === 'public' ? 'globe' : 'lock'} size={9} />
                      {repo.visibility === 'public' ? '公开' : '私有'}
                    </span>
                  </div>
                  <p class="mt-0.5 truncate text-[11.5px] text-ink-400">
                    {repo.description || '暂无描述'} · 推送于 {relativeTime(repo.pushed_at)}
                  </p>
                </div>

                <button
                  type="button"
                  class="btn btn-ghost btn-sm px-2 text-ink-400 hover:text-danger"
                  onclick={() => askRepo(repo)}
                  aria-label={`删除仓库 ${repo.owner}/${repo.name}`}
                >
                  <Icon name="trash" size={14} />
                </button>
              </div>
            {/each}
          </div>
        {/if}
      </section>

      <section class="card mt-4 overflow-hidden">
        <div class="flex items-center justify-between border-b border-line-soft px-5 py-3">
          <h2 class="text-[14px] font-semibold">审计日志</h2>
          <span class="text-[12px] text-ink-400">最近 {audit.length} 条</span>
        </div>

        {#if audit.length === 0}
          <div class="px-5 py-10 text-center text-[13px] text-ink-400">还没有管理操作</div>
        {:else}
          <div class="divide-y divide-line-faint">
            {#each audit as log (log.id)}
              <div class="flex items-start gap-3 px-4 py-3 sm:px-5">
                <span class="mt-0.5 grid h-7 w-7 shrink-0 place-items-center rounded-md bg-surface-soft text-ink-400">
                  <Icon name={auditIcon(log.action)} size={13} />
                </span>
                <div class="min-w-0 flex-1">
                  <p class="text-[13px]">{log.detail}</p>
                  <p class="mt-0.5 text-[11.5px] text-ink-400">
                    {log.actor} · {relativeTime(log.created_at)}
                  </p>
                </div>
                <span class="badge shrink-0">{auditLabels[log.action] || log.action}</span>
              </div>
            {/each}
          </div>
        {/if}
      </section>
    {/if}
  </div>
</main>

<Modal
  open={pendingUser !== null}
  title={pendingUser ? userModalTitle(pendingUser.action) : ''}
  onclose={() => (pendingUser = null)}
>
  <div class="space-y-4">
    <p class="text-[13px] leading-relaxed text-ink-500">
      {#if pendingUser?.action === 'promote'}
        将 <span class="font-medium text-ink-800">{pendingUser.user.username}</span> 设为管理员，可获得全部用户与仓库的管理权限。
      {:else if pendingUser?.action === 'demote'}
        取消 <span class="font-medium text-ink-800">{pendingUser.user.username}</span> 的管理员权限，该账号将恢复为普通用户。
      {:else if pendingUser?.action === 'disable'}
        禁用 <span class="font-medium text-ink-800">{pendingUser.user.username}</span> 后，其登录、现有会话与访问令牌立即失效。
      {:else if pendingUser?.action === 'enable'}
        启用 <span class="font-medium text-ink-800">{pendingUser.user.username}</span> 后，该账号可以重新登录，已有令牌恢复可用。
      {/if}
    </p>
    <div class="flex justify-end gap-2">
      <button type="button" class="btn btn-secondary" onclick={() => (pendingUser = null)}>取消</button>
      <button
        type="button"
        class={pendingUser?.action === 'disable' ? 'btn btn-danger' : 'btn btn-primary'}
        onclick={applyUserAction}
        disabled={working}
      >
        {working ? '处理中…' : pendingUser ? userModalConfirm(pendingUser.action) : '确认'}
      </button>
    </div>
  </div>
</Modal>

<Modal open={pendingRepo !== null} title="删除仓库" onclose={closeRepo}>
  <div class="space-y-3">
    <p class="text-[13px] leading-relaxed text-ink-500">
      此操作不可撤销。输入
      <span class="font-mono font-semibold text-ink-800">
        {pendingRepo?.owner}/{pendingRepo?.name}
      </span>
      以确认删除。
    </p>
    <input
      class="input"
      bind:value={confirmName}
      placeholder={`${pendingRepo?.owner}/${pendingRepo?.name}`}
      autocomplete="off"
      aria-label="确认仓库路径"
    />
    {#if error}
      <p class="rounded-md bg-danger-soft px-3 py-2 text-[12.5px] text-danger">{error}</p>
    {/if}
    <div class="flex justify-end gap-2 pt-1">
      <button type="button" class="btn btn-secondary" onclick={closeRepo}>取消</button>
      <button type="button" class="btn btn-danger" disabled={!canDelete || working} onclick={removeRepo}>
        {working ? '删除中…' : '永久删除'}
      </button>
    </div>
  </div>
</Modal>
