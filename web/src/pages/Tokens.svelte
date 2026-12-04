<script>
  // 令牌管理页：HTTPS 访问令牌与 SSH 公钥。
  import Icon from '../components/Icon.svelte';
  import PageHeader from '../components/PageHeader.svelte';
  import CopyButton from '../components/CopyButton.svelte';
  import Modal from '../components/Modal.svelte';
  import SshKeyPanel from '../components/SshKeyPanel.svelte';
  import { api } from '../lib/api.js';
  import { onMount } from 'svelte';
  import { relativeTime } from '../lib/format.js';

  let tokens = $state([]);
  let loading = $state(true);
  let error = $state('');
  let name = $state('');
  let creating = $state(false);
  let created = $state(null);
  let pendingDelete = $state(null);
  let deleting = $state(false);
  // 新建令牌弹窗开关。
  let formOpen = $state(false);

  // 页面分区：访问令牌与 SSH 公钥。
  const TABS = [
    { id: 'token', label: '访问令牌' },
    { id: 'ssh', label: 'SSH 公钥' },
  ];

  // 当前分区。
  let tab = $state('token');

  /// 加载 Token 列表。
  async function load() {
    loading = true;
    try {
      tokens = await api.listTokens();
    } catch (cause) {
      error = cause.message;
    } finally {
      loading = false;
    }
  }

  /// 创建 Token，并把明文展示一次。
  async function create(event) {
    event.preventDefault();
    creating = true;
    error = '';

    try {
      const data = await api.createToken({ name });
      created = data;
      name = '';
      formOpen = false;
      await load();
    } catch (cause) {
      error = cause.message;
    } finally {
      creating = false;
    }
  }

  /// 删除选中的 Token。
  async function remove() {
    if (!pendingDelete) return;
    deleting = true;

    try {
      await api.deleteToken(pendingDelete.id);
      pendingDelete = null;
      await load();
    } catch (cause) {
      error = cause.message;
    } finally {
      deleting = false;
    }
  }

  onMount(load);
</script>

<div>
  <PageHeader
    title="令牌"
    description="HTTPS 使用访问令牌，SSH 使用公钥；公钥与令牌都可以随时撤销。"
  />

  <div class="border-b border-line-soft px-5 sm:px-7">
    <nav class="-mb-px flex gap-1" aria-label="令牌分区">
      {#each TABS as item (item.id)}
        <button
          type="button"
          role="tab"
          aria-selected={tab === item.id}
          class="border-b-2 px-3 py-2.5 text-[13px] transition-colors {tab === item.id
            ? 'border-brand-500 font-medium text-brand-700'
            : 'border-transparent text-ink-500 hover:text-ink-800'}"
          onclick={() => (tab = item.id)}
        >
          {item.label}
        </button>
      {/each}
    </nav>
  </div>

  <div class="max-w-[860px] px-5 py-6 sm:px-7">
    {#if tab === 'token'}

    {#if created}
      <section class="mb-4 overflow-hidden rounded-lg border border-warning-line bg-warning-soft">
        <div class="flex items-center gap-2 border-b border-warning-line px-4 py-2.5 text-[12.5px] font-medium text-warning-strong">
          <Icon name="warning" size={14} />
          请立即保存，此令牌不会再次显示
        </div>
        <div class="flex flex-wrap items-center gap-2 px-4 py-3">
          <code class="min-w-0 flex-1 break-all rounded-md bg-surface px-3 py-2 font-mono text-[12.5px] text-ink-800">
            {created.plain_text}
          </code>
          <CopyButton value={created.plain_text} label="复制令牌" />
          <button type="button" class="btn btn-ghost btn-sm" onclick={() => (created = null)}>
            我已保存
          </button>
        </div>
      </section>
    {/if}

    <section class="overflow-hidden rounded-lg border border-line-soft">
      <div class="flex items-center justify-between border-b border-line-soft bg-surface-muted px-4 py-2.5">
        <div class="flex items-center gap-2">
          <h2 class="text-[13px] font-semibold">访问令牌</h2>
          {#if !loading}<span class="text-[12px] text-ink-400">{tokens.length} 个</span>{/if}
        </div>
        <button
          type="button"
          class="btn btn-secondary btn-sm"
          onclick={() => ((name = ''), (error = ''), (formOpen = true))}
        >
          <Icon name="plus" size={13} /> 新建
        </button>
      </div>

      {#if error}
        <p class="border-b border-danger-line bg-danger-soft px-4 py-2 text-[12.5px] text-danger">{error}</p>
      {/if}

      {#if loading}
        <div class="divide-y divide-line-faint">
          {#each Array(2) as _, index (index)}
            <div class="flex items-center gap-3 px-4 py-3">
              <div class="h-4 w-40 animate-pulse rounded bg-surface-strong"></div>
            </div>
          {/each}
        </div>
      {:else if tokens.length === 0}
        <div class="px-4 py-10 text-center text-[13px] text-ink-400">还没有令牌</div>
      {:else}
        <div class="divide-y divide-line-faint">
          {#each tokens as token (token.id)}
            <div class="flex flex-wrap items-center gap-3 px-4 py-3">
              <Icon name="key" size={15} class="text-ink-400" />
              <div class="min-w-0 flex-1">
                <p class="truncate text-[13px] font-medium">{token.name}</p>
                <p class="mt-0.5 font-mono text-[11px] text-ink-400">{token.prefix}…</p>
              </div>
              <div class="hidden text-right text-[11px] leading-4 text-ink-400 sm:block">
                <p>创建于 {relativeTime(token.created_at)}</p>
                <p>{token.last_used_at ? `最近使用 ${relativeTime(token.last_used_at)}` : '尚未使用'}</p>
              </div>
              <button
                type="button"
                class="btn btn-ghost btn-sm px-2 text-ink-400 hover:text-danger"
                onclick={() => (pendingDelete = token)}
                aria-label={`删除令牌 ${token.name}`}
              >
                <Icon name="trash" size={14} />
              </button>
            </div>
          {/each}
        </div>
      {/if}
    </section>
    {:else}
      <SshKeyPanel />
    {/if}
  </div>
</div>

<Modal open={formOpen} title="新建访问令牌" onclose={() => (formOpen = false)}>
  <form class="space-y-4" onsubmit={create}>
    <div>
      <label class="label" for="token-name">名称</label>
      <input
        id="token-name"
        class="input"
        bind:value={name}
        placeholder="例如：MacBook"
        maxlength="64"
        required
      />
      <p class="mt-1.5 text-[11px] text-ink-400">
        令牌只在创建时显示一次，Git 推送时作为密码使用。
      </p>
    </div>
    {#if error}
      <p class="rounded-md bg-danger-soft px-3 py-2 text-[12px] text-danger">{error}</p>
    {/if}
    <div class="flex justify-end gap-2">
      <button type="button" class="btn btn-ghost" onclick={() => (formOpen = false)}>取消</button>
      <button type="submit" class="btn btn-primary" disabled={creating || !name.trim()}>
        {creating ? '创建中…' : '创建'}
      </button>
    </div>
  </form>
</Modal>

<Modal open={Boolean(pendingDelete)} title="删除令牌" onclose={() => (pendingDelete = null)}>
  <div class="space-y-4">
    <p class="text-[13px] leading-relaxed text-ink-500">
      删除后，使用
      <span class="font-medium text-ink-800">{pendingDelete?.name}</span>
      的客户端将无法继续推送或拉取。
    </p>
    <div class="flex justify-end gap-2">
      <button type="button" class="btn btn-secondary" onclick={() => (pendingDelete = null)}>取消</button>
      <button type="button" class="btn btn-danger" onclick={remove} disabled={deleting}>
        {deleting ? '删除中…' : '删除'}
      </button>
    </div>
  </div>
</Modal>
