<script>
  // 仓库设置：编辑基本信息、查看推送地址、删除仓库。
  import Icon from './Icon.svelte';
  import CopyButton from './CopyButton.svelte';
  import Modal from './Modal.svelte';
  import { api } from '../lib/api.js';
  import { meta } from '../lib/meta.svelte.js';
  import { navigate } from '../lib/router.svelte.js';
  import { absoluteTime } from '../lib/format.js';

  let { repository, onupdated = () => {} } = $props();

  let description = $state(repository.description);
  let visibility = $state(repository.visibility);
  let saving = $state(false);
  let saved = $state(false);
  let saveError = $state('');
  let confirmOpen = $state(false);
  let confirmName = $state('');
  let deleting = $state(false);
  let error = $state('');

  // 表单是否有未保存的修改。
  const dirty = $derived(
    description.trim() !== repository.description || visibility !== repository.visibility,
  );

  // 删除确认是否匹配仓库名。
  const canDelete = $derived(confirmName.trim() === repository.name && !deleting);

  /// 保存描述与可见性。
  async function save(event) {
    event.preventDefault();
    saving = true;
    saved = false;
    saveError = '';

    try {
      const updated = await api.updateRepo(repository.owner, repository.name, {
        description: description.trim(),
        visibility,
      });
      description = updated.description;
      visibility = updated.visibility;
      onupdated(updated);
      saved = true;
      setTimeout(() => (saved = false), 2000);
    } catch (cause) {
      saveError = cause.message;
    } finally {
      saving = false;
    }
  }

  /// 关闭确认框并重置状态。
  function closeConfirm() {
    confirmOpen = false;
    confirmName = '';
    error = '';
  }

  /// 删除仓库并回到首页。
  async function deleteRepository() {
    if (!canDelete) return;
    deleting = true;
    error = '';
    try {
      await api.deleteRepo(repository.owner, repository.name);
      navigate('/');
    } catch (cause) {
      error = cause.message;
    } finally {
      deleting = false;
    }
  }

  /// 首次推送命令。
  const pushCommand = $derived(
    `git remote add origin ${repository.clone_url}\ngit push -u origin ${repository.default_branch}`,
  );

  /// SSH 克隆地址。
  const sshCloneUrl = $derived(
    meta.sshUrl ? `${meta.sshUrl}/${repository.owner}/${repository.name}.git` : '',
  );
</script>

<div class="rise space-y-4">
  <section class="card overflow-hidden">
    <div class="border-b border-line-soft px-5 py-3">
      <h1 class="text-[14px] font-semibold">通用</h1>
    </div>

    <form class="space-y-4 px-5 py-4" onsubmit={save}>
      <div class="grid gap-1 sm:grid-cols-[160px_1fr] sm:items-center">
        <span class="text-[13px] text-ink-500">名称</span>
        <span class="text-[13px] font-medium">{repository.name}</span>
      </div>

      <div class="grid gap-1.5 sm:grid-cols-[160px_1fr] sm:items-start">
        <label class="pt-0.5 text-[13px] text-ink-500" for="repo-description">描述</label>
        <textarea
          id="repo-description"
          class="input"
          rows="3"
          maxlength="512"
          bind:value={description}
          placeholder="补充这个仓库的用途"
        ></textarea>
      </div>

      <div class="grid gap-1.5 sm:grid-cols-[160px_1fr] sm:items-center">
        <span class="text-[13px] text-ink-500">可见性</span>
        <div class="flex gap-2">
          <label
            class="flex cursor-pointer items-center gap-1.5 rounded-lg border px-3 py-1.5 text-[12.5px] transition
              {visibility === 'private'
                ? 'border-brand-400 bg-brand-50/60 font-medium text-brand-700'
                : 'border-line-soft text-ink-600 hover:border-line-hover'}"
          >
            <input type="radio" class="accent-brand-500" value="private" bind:group={visibility} />
            <Icon name="lock" size={12} />
            私有
          </label>
          <label
            class="flex cursor-pointer items-center gap-1.5 rounded-lg border px-3 py-1.5 text-[12.5px] transition
              {visibility === 'public'
                ? 'border-brand-400 bg-brand-50/60 font-medium text-brand-700'
                : 'border-line-soft text-ink-600 hover:border-line-hover'}"
          >
            <input type="radio" class="accent-brand-500" value="public" bind:group={visibility} />
            <Icon name="globe" size={12} />
            公开
          </label>
        </div>
      </div>

      <div class="grid gap-1 sm:grid-cols-[160px_1fr] sm:items-center">
        <span class="text-[13px] text-ink-500">默认分支</span>
        <span class="flex items-center gap-1.5 font-mono text-[12.5px]">
          <Icon name="branch" size={13} class="text-ink-400" />
          {repository.default_branch}
        </span>
      </div>

      <div class="grid gap-1 sm:grid-cols-[160px_1fr] sm:items-center">
        <span class="text-[13px] text-ink-500">创建时间</span>
        <span class="text-[13px] text-ink-500">{absoluteTime(repository.created_at)}</span>
      </div>

      {#if saveError}
        <p class="rounded-md bg-danger-soft px-3 py-2 text-[12.5px] text-danger">{saveError}</p>
      {/if}

      <div class="flex items-center justify-end gap-3 border-t border-line-faint pt-3">
        {#if saved}
          <span class="flex items-center gap-1 text-[12px] text-success">
            <Icon name="check" size={13} />
            已保存
          </span>
        {/if}
        <button type="submit" class="btn btn-primary btn-sm" disabled={saving || !dirty}>
          {saving ? '保存中…' : '保存修改'}
        </button>
      </div>
    </form>
  </section>

  <section class="card overflow-hidden">
    <div class="border-b border-line-soft px-5 py-3">
      <h1 class="text-[14px] font-semibold">推送地址</h1>
    </div>
    <div class="space-y-3 px-5 py-4">
      <div class="flex flex-wrap items-center gap-2">
        <span class="w-12 shrink-0 text-[11px] font-medium uppercase tracking-wider text-ink-400">
          HTTPS
        </span>
        <code class="min-w-0 flex-1 truncate rounded-lg border border-line bg-surface-muted px-3 py-2 font-mono text-[12px] text-ink-600">
          {repository.clone_url}
        </code>
        <CopyButton value={repository.clone_url} label="复制地址" />
      </div>
      {#if sshCloneUrl}
        <div class="flex flex-wrap items-center gap-2">
          <span class="w-12 shrink-0 text-[11px] font-medium uppercase tracking-wider text-ink-400">
            SSH
          </span>
          <code class="min-w-0 flex-1 truncate rounded-lg border border-line bg-surface-muted px-3 py-2 font-mono text-[12px] text-ink-600">
            {sshCloneUrl}
          </code>
          <CopyButton value={sshCloneUrl} label="复制 SSH 地址" />
        </div>
      {/if}
      <pre class="overflow-x-auto rounded-lg bg-code p-4 font-mono text-[12px] leading-relaxed text-code-text"><code>{pushCommand}</code></pre>
      <p class="text-[12px] text-ink-400">
        HTTPS 推送使用用户名与
        <a href="/tokens" class="link">访问令牌</a>
        作为密码；SSH 使用
        <a href="/profile" class="link">已登记公钥</a>。
      </p>
    </div>
  </section>

  <section class="overflow-hidden rounded-xl border border-danger-line bg-surface">
    <div class="border-b border-danger-line bg-danger-soft px-5 py-3">
      <h1 class="text-[14px] font-semibold text-danger-strong">删除仓库</h1>
    </div>
    <div class="flex flex-col gap-3 px-5 py-4 sm:flex-row sm:items-center sm:justify-between">
      <p class="text-[12.5px] leading-relaxed text-ink-500">
        删除后，仓库元数据与全部 Git 数据不可恢复。
      </p>
      <button type="button" class="btn btn-danger shrink-0" onclick={() => (confirmOpen = true)}>
        <Icon name="trash" size={14} />
        删除仓库
      </button>
    </div>
  </section>
</div>

<Modal open={confirmOpen} title="删除仓库" onclose={closeConfirm}>
  <div class="space-y-3">
    <p class="text-[13px] leading-relaxed text-ink-500">
      此操作不可撤销。输入
      <span class="font-mono font-semibold text-ink-800">{repository.name}</span>
      以确认删除。
    </p>
    <input
      class="input"
      bind:value={confirmName}
      placeholder={repository.name}
      autocomplete="off"
      aria-label="确认仓库名"
    />
    {#if error}
      <p class="rounded-md bg-danger-soft px-3 py-2 text-[12.5px] text-danger">{error}</p>
    {/if}
    <div class="flex justify-end gap-2 pt-1">
      <button type="button" class="btn btn-secondary" onclick={closeConfirm}>取消</button>
      <button type="button" class="btn btn-danger" disabled={!canDelete} onclick={deleteRepository}>
        {deleting ? '删除中…' : '永久删除'}
      </button>
    </div>
  </div>
</Modal>
