<script>
  // SSH 公钥面板：公钥列表、新增与删除，供令牌页复用。
  import Icon from './Icon.svelte';
  import Modal from './Modal.svelte';
  import { api } from '../lib/api.js';
  import { meta } from '../lib/meta.svelte.js';
  import { relativeTime } from '../lib/format.js';
  import { onMount } from 'svelte';

  // SSH 公钥列表。
  let sshKeys = $state([]);
  // SSH 公钥加载状态。
  let sshLoading = $state(true);
  // SSH 公钥错误提示。
  let sshError = $state('');
  // 新增公钥弹窗开关。
  let sshModalOpen = $state(false);
  // 新增公钥名称。
  let sshName = $state('');
  // 新增公钥内容。
  let sshPublicKey = $state('');
  // 新增公钥保存状态。
  let sshSaving = $state(false);
  // 待删除公钥。
  let pendingSshKey = $state(null);
  // 删除状态。
  let sshDeleting = $state(false);

  /// 加载 SSH 公钥列表。
  async function loadSshKeys() {
    sshLoading = true;
    try {
      sshKeys = await api.listSshKeys();
    } catch (cause) {
      sshError = cause.message;
    } finally {
      sshLoading = false;
    }
  }

  onMount(loadSshKeys);

  /// 打开新增公钥弹窗。
  function openSshModal() {
    sshName = '';
    sshPublicKey = '';
    sshError = '';
    sshModalOpen = true;
  }

  /// 关闭新增公钥弹窗。
  function closeSshModal() {
    sshModalOpen = false;
    sshError = '';
  }

  /// 新增 SSH 公钥。
  async function addSshKey() {
    sshSaving = true;
    sshError = '';

    try {
      const created = await api.addSshKey({ name: sshName, public_key: sshPublicKey });
      sshKeys = [created, ...sshKeys];
      closeSshModal();
    } catch (cause) {
      sshError = cause.message;
    } finally {
      sshSaving = false;
    }
  }

  /// 删除 SSH 公钥。
  async function deleteSshKey() {
    if (!pendingSshKey) return;
    sshDeleting = true;

    try {
      await api.deleteSshKey(pendingSshKey.id);
      sshKeys = sshKeys.filter((key) => key.id !== pendingSshKey.id);
      pendingSshKey = null;
    } catch (cause) {
      sshError = cause.message;
    } finally {
      sshDeleting = false;
    }
  }

  /// 截断公钥文本，避免列表过长。
  function shortenKey(text) {
    return text.length > 58 ? `${text.slice(0, 42)}…${text.slice(-12)}` : text;
  }
</script>

<section class="overflow-hidden rounded-lg border border-line-soft">
  <div class="flex items-center justify-between border-b border-line-soft bg-surface-muted px-4 py-2.5">
    <div class="flex items-center gap-2">
      <h2 class="text-[13px] font-semibold">SSH 公钥</h2>
      {#if !sshLoading}
        <span class="text-[11.5px] text-ink-400">{sshKeys.length} 个</span>
      {/if}
    </div>
    {#if meta.sshEnabled}
      <button type="button" class="btn btn-secondary btn-sm" onclick={openSshModal}>
        <Icon name="plus" size={13} /> 添加公钥
      </button>
    {/if}
  </div>

  {#if !meta.sshEnabled}
    <p class="px-5 py-4 text-[13px] text-ink-400">SSH 传输未启用，当前可通过 HTTPS 与访问令牌推送代码。</p>
  {:else if sshLoading}
    <div class="space-y-2 px-5 py-4">
      {#each Array(2) as _, index (index)}
        <div class="h-10 animate-pulse rounded-md bg-surface-inset"></div>
      {/each}
    </div>
  {:else if sshKeys.length === 0}
    <div class="flex flex-col items-center gap-1.5 px-5 py-9 text-center">
      <Icon name="key" size={20} class="text-ink-400" />
      <p class="text-[13px] text-ink-500">还没有登记 SSH 公钥</p>
      {#if meta.sshUrl}
        <p class="font-mono text-[11.5px] text-ink-400">{meta.sshUrl}</p>
      {/if}
    </div>
  {:else}
    <ul class="divide-y divide-line-faint">
      {#each sshKeys as key (key.id)}
        <li class="flex items-start gap-3 px-5 py-3.5">
          <span
            class="mt-0.5 grid h-8 w-8 shrink-0 place-items-center rounded-md bg-surface-inset text-ink-500"
          >
            <Icon name="key" size={15} />
          </span>
          <div class="min-w-0 flex-1">
            <div class="flex flex-wrap items-center gap-2">
              <p class="truncate text-[13px] font-medium">{key.name}</p>
              <span class="badge">{key.key_type}</span>
            </div>
            <p class="mt-1 truncate font-mono text-[11.5px] text-ink-400" title={key.fingerprint}>
              {key.fingerprint}
            </p>
            <p class="mt-0.5 truncate font-mono text-[11px] text-ink-400/80">
              {shortenKey(key.public_key)}
            </p>
            <p class="mt-1 text-[11px] text-ink-400">
              添加于 {relativeTime(key.created_at)}
              {#if key.last_used_at}
                · 最近使用 {relativeTime(key.last_used_at)}
              {/if}
            </p>
          </div>
          <button
            type="button"
            class="btn btn-ghost btn-sm shrink-0 text-danger hover:bg-danger-soft"
            onclick={() => (pendingSshKey = key)}
          >
            删除
          </button>
        </li>
      {/each}
    </ul>
  {/if}

  {#if sshError && meta.sshEnabled}
    <p class="border-t border-line-faint px-5 py-2.5 text-[12px] text-danger">{sshError}</p>
  {/if}
</section>

<Modal open={sshModalOpen} title="添加 SSH 公钥" onclose={closeSshModal}>
  <form class="space-y-4" onsubmit={(event) => (event.preventDefault(), addSshKey())}>
    <div>
      <label class="label" for="ssh-name">名称</label>
      <input
        id="ssh-name"
        class="input"
        bind:value={sshName}
        maxlength="64"
        placeholder="例如：MacBook"
        autocomplete="off"
      />
    </div>
    <div>
      <label class="label" for="ssh-public-key">公钥</label>
      <textarea
        id="ssh-public-key"
        class="input font-mono text-[12px]"
        bind:value={sshPublicKey}
        rows="4"
        spellcheck="false"
        placeholder="ssh-ed25519 AAAA… 用户@主机"
      ></textarea>
      <p class="mt-1.5 text-[11px] text-ink-400">
        粘贴 <span class="font-mono">~/.ssh/id_ed25519.pub</span> 的内容。
      </p>
    </div>
    {#if sshError}
      <p class="rounded-md bg-danger-soft px-3 py-2 text-[12px] text-danger">{sshError}</p>
    {/if}
    <div class="flex justify-end gap-2">
      <button type="button" class="btn btn-ghost" onclick={closeSshModal}>取消</button>
      <button
        type="submit"
        class="btn btn-primary"
        disabled={sshSaving || !sshName.trim() || !sshPublicKey.trim()}
      >
        {sshSaving ? '添加中…' : '添加'}
      </button>
    </div>
  </form>
</Modal>

<Modal open={Boolean(pendingSshKey)} title="删除 SSH 公钥" onclose={() => (pendingSshKey = null)}>
  <p class="text-[13px] text-ink-500">
    删除后，使用该公钥的客户端将无法继续通过 SSH 访问仓库。
  </p>
  <p class="mt-2 truncate rounded-md bg-surface-inset px-3 py-2 font-mono text-[12px]">
    {pendingSshKey?.name}
  </p>
  <div class="mt-5 flex justify-end gap-2">
    <button type="button" class="btn btn-ghost" onclick={() => (pendingSshKey = null)}>取消</button>
    <button type="button" class="btn btn-danger" disabled={sshDeleting} onclick={deleteSshKey}>
      {sshDeleting ? '删除中…' : '删除'}
    </button>
  </div>
</Modal>
