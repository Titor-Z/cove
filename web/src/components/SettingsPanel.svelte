<script>
  // 仓库设置：编辑基本信息、查看推送地址、删除仓库。
  import Icon from './Icon.svelte';
  import CopyButton from './CopyButton.svelte';
  import Modal from './Modal.svelte';
  import ProjectAvatar from './ProjectAvatar.svelte';
  import { api } from '../lib/api.js';
  import { meta } from '../lib/meta.svelte.js';
  import { navigate, projectPath } from '../lib/router.svelte.js';
  import { absoluteTime } from '../lib/format.js';

  let { repository, onupdated = () => {} } = $props();

  let repoName = $state(repository.name);
  let description = $state(repository.description);
  let logoUrl = $state(repository.logo_url || '');
  let website = $state(repository.website || '');
  let topics = $state([...(repository.topics || [])]);
  let topicInput = $state('');
  let visibility = $state(repository.visibility);
  let saving = $state(false);
  let saved = $state(false);
  let saveError = $state('');
  let confirmOpen = $state(false);
  let confirmName = $state('');
  let deleting = $state(false);
  let error = $state('');
  let uploadingLogo = $state(false);
  let logoError = $state('');

  // 表单是否有未保存的修改。
  const dirty = $derived(
    repoName.trim() !== repository.name ||
      description.trim() !== repository.description ||
      logoUrl.trim() !== (repository.logo_url || '') ||
      website.trim() !== (repository.website || '') ||
      topics.join(' ') !== (repository.topics || []).join(' ') ||
      visibility !== repository.visibility,
  );

  /// 追加主题标签，回车或逗号触发。
  function addTopics(raw) {
    const additions = raw
      .split(/[,，\s]+/)
      .map((item) => item.trim().replace(/^#/, '').toLowerCase())
      .filter(Boolean);
    topics = [...topics, ...additions.filter((topic) => !topics.includes(topic))].slice(0, 20);
    topicInput = '';
  }

  /// 输入框回车时提交标签。
  function handleTopicKey(event) {
    if (event.key !== 'Enter' && event.key !== ',') return;
    event.preventDefault();
    addTopics(topicInput);
  }

  /// 删除某个主题标签。
  function removeTopic(topic) {
    topics = topics.filter((item) => item !== topic);
  }

  // 删除确认是否匹配仓库名。
  const canDelete = $derived(confirmName.trim() === repository.name && !deleting);

  /// 读取本地文件为 data URL。
  function readFileAsDataUrl(file) {
    return new Promise((resolve, reject) => {
      const reader = new FileReader();
      reader.onload = () => resolve(reader.result);
      reader.onerror = () => reject(new Error('读取图片失败'));
      reader.readAsDataURL(file);
    });
  }

  /// 上传本地图片作为项目 LOGO，成功后 logoUrl 指向本站地址。
  async function uploadLogo(event) {
    const input = event.currentTarget;
    const file = input.files?.[0];
    if (!file) return;

    uploadingLogo = true;
    logoError = '';
    try {
      const dataUrl = await readFileAsDataUrl(file);
      const updated = await api.uploadRepoLogo(repository.owner, repository.name, dataUrl);
      logoUrl = updated.logo_url || '';
      onupdated(updated);
    } catch (cause) {
      logoError = cause.message;
    } finally {
      uploadingLogo = false;
      input.value = '';
    }
  }

  /// 保存描述与可见性。
  async function save(event) {
    event.preventDefault();
    saving = true;
    saved = false;
    saveError = '';

    try {
      const updated = await api.updateRepo(repository.owner, repository.name, {
        name: repoName.trim(),
        description: description.trim(),
        logo_url: logoUrl.trim(),
        website: website.trim(),
        topics,
        visibility,
      });
      repoName = updated.name;
      description = updated.description;
      logoUrl = updated.logo_url || '';
      website = updated.website || '';
      topics = [...(updated.topics || [])];
      visibility = updated.visibility;
      onupdated(updated);
      saved = true;
      setTimeout(() => (saved = false), 2000);

      // 改名后跳到新地址，避免地址栏停留在旧名。
      if (updated.name !== repository.name) {
        navigate(projectPath(updated.owner, updated.name, 'settings'), { replace: true });
      }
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

<div class="max-w-4xl space-y-4">
  <section class="overflow-hidden rounded-lg border border-line-soft">
    <div class="border-b border-line-soft bg-surface-muted px-4 py-2.5">
      <h2 class="text-[13px] font-semibold">通用</h2>
    </div>

    <form class="space-y-4 px-5 py-4" onsubmit={save}>
      <div class="grid gap-1.5 sm:grid-cols-[160px_1fr] sm:items-center">
        <label class="text-[13px] text-ink-500" for="repo-name">名称</label>
        <div class="space-y-1">
          <input
            id="repo-name"
            class="input"
            bind:value={repoName}
            maxlength="64"
            autocomplete="off"
          />
          <p class="text-[11.5px] text-ink-400">修改后克隆地址同步变化，旧地址仍可用。</p>
        </div>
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
            class="flex cursor-pointer items-center gap-1.5 rounded-md border px-3 py-1.5 text-[12.5px] transition
              {visibility === 'private'
                ? 'border-brand-500 bg-brand-50 font-medium text-brand-700'
                : 'border-line-strong text-ink-600 hover:border-line-hover'}"
          >
            <input type="radio" class="accent-brand-500" value="private" bind:group={visibility} />
            <Icon name="lock" size={12} />
            私有
          </label>
          <label
            class="flex cursor-pointer items-center gap-1.5 rounded-md border px-3 py-1.5 text-[12.5px] transition
              {visibility === 'public'
                ? 'border-brand-500 bg-brand-50 font-medium text-brand-700'
                : 'border-line-strong text-ink-600 hover:border-line-hover'}"
          >
            <input type="radio" class="accent-brand-500" value="public" bind:group={visibility} />
            <Icon name="globe" size={12} />
            公开
          </label>
        </div>
      </div>

      <div class="grid gap-1.5 sm:grid-cols-[160px_1fr] sm:items-start">
        <label class="pt-0.5 text-[13px] text-ink-500" for="repo-logo">项目 LOGO</label>
        <div class="flex items-start gap-3">
          <ProjectAvatar repository={{ name: repoName, logo_url: logoUrl }} size={44} />
          <div class="min-w-0 flex-1 space-y-1">
            <div class="flex gap-2">
              <input
                id="repo-logo"
                class="input min-w-0 flex-1"
                type="url"
                bind:value={logoUrl}
                placeholder="https://example.com/logo.svg"
              />
              <label class="btn btn-secondary btn-sm shrink-0 cursor-pointer">
                {uploadingLogo ? '上传中…' : '上传'}
                <input
                  type="file"
                  class="hidden"
                  accept="image/png,image/jpeg,image/webp"
                  onchange={uploadLogo}
                  disabled={uploadingLogo}
                />
              </label>
            </div>
            <p class="text-[11.5px] text-ink-400">上传图片或填写图片地址，留空使用默认图标。</p>
            {#if logoError}
              <p class="text-[11.5px] text-danger">{logoError}</p>
            {/if}
          </div>
        </div>
      </div>

      <div class="grid gap-1.5 sm:grid-cols-[160px_1fr] sm:items-start">
        <label class="pt-0.5 text-[13px] text-ink-500" for="repo-website">主页地址</label>
        <div class="space-y-1">
          <input
            id="repo-website"
            class="input"
            type="url"
            bind:value={website}
            placeholder="https://example.com"
          />
          <p class="text-[11.5px] text-ink-400">显示在「关于」栏，需以 http:// 或 https:// 开头。</p>
        </div>
      </div>

      <div class="grid gap-1.5 sm:grid-cols-[160px_1fr] sm:items-start">
        <label class="pt-0.5 text-[13px] text-ink-500" for="repo-topics">主题</label>
        <div class="space-y-1">
          <div
            class="flex min-h-9 flex-wrap items-center gap-1.5 rounded-md border border-line-strong bg-surface px-2 py-1.5 focus-within:border-brand-500"
          >
            {#each topics as topic (topic)}
              <span class="flex items-center gap-1 rounded-full bg-brand-50 py-0.5 pl-2 pr-1 text-[11.5px] font-medium text-brand-700">
                {topic}
                <button
                  type="button"
                  class="grid h-4 w-4 place-items-center rounded-full transition-colors hover:bg-brand-100"
                  onclick={() => removeTopic(topic)}
                  aria-label={`删除主题 ${topic}`}
                >
                  <Icon name="x" size={10} />
                </button>
              </span>
            {/each}
            <input
              id="repo-topics"
              class="min-w-[120px] flex-1 border-0 bg-transparent p-0 text-[12.5px] text-ink-900 placeholder:text-ink-400 focus:outline-none"
              bind:value={topicInput}
              onkeydown={handleTopicKey}
              onblur={() => addTopics(topicInput)}
              placeholder={topics.length ? '' : '输入后回车添加，如 rust'}
            />
          </div>
          <p class="text-[11.5px] text-ink-400">
            最多 20 个，只能包含小写字母、数字、连字符与下划线。
          </p>
        </div>
      </div>

      <div class="grid gap-1.5 sm:grid-cols-[160px_1fr] sm:items-center">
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

  <section class="overflow-hidden rounded-lg border border-line-soft">
    <div class="border-b border-line-soft bg-surface-muted px-4 py-2.5">
      <h2 class="text-[13px] font-semibold">推送地址</h2>
    </div>
    <div class="space-y-3 px-5 py-4">
      <div class="flex flex-wrap items-center gap-2">
        <span class="w-12 shrink-0 text-[11px] font-medium uppercase tracking-wider text-ink-400">
          HTTPS
        </span>
        <code class="min-w-0 flex-1 truncate rounded-md border border-line-soft bg-surface-muted px-2.5 py-1.5 font-mono text-[12px] text-ink-600">
          {repository.clone_url}
        </code>
        <CopyButton value={repository.clone_url} label="复制地址" />
      </div>
      {#if sshCloneUrl}
        <div class="flex flex-wrap items-center gap-2">
          <span class="w-12 shrink-0 text-[11px] font-medium uppercase tracking-wider text-ink-400">
            SSH
          </span>
          <code class="min-w-0 flex-1 truncate rounded-md border border-line-soft bg-surface-muted px-2.5 py-1.5 font-mono text-[12px] text-ink-600">
            {sshCloneUrl}
          </code>
          <CopyButton value={sshCloneUrl} label="复制 SSH 地址" />
        </div>
      {/if}
      <pre class="overflow-x-auto rounded-md bg-code p-4 font-mono text-[12px] leading-relaxed text-code-text"><code>{pushCommand}</code></pre>
      <p class="text-[12px] text-ink-400">
        HTTPS 推送使用用户名与
        <a href="/tokens" class="link">访问令牌</a>
        作为密码；SSH 使用
        <a href="/profile" class="link">已登记公钥</a>。
      </p>
    </div>
  </section>

  <section class="overflow-hidden rounded-lg border border-danger-line bg-surface">
    <div class="border-b border-danger-line bg-danger-soft px-4 py-2.5">
      <h2 class="text-[13px] font-semibold text-danger-strong">删除仓库</h2>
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
