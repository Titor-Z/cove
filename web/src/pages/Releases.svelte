<script>
  // 发行视图：列表与详情共用一页，编辑通过弹窗完成。
  import Icon from '../components/Icon.svelte';
  import Modal from '../components/Modal.svelte';
  import { api } from '../lib/api.js';
  import { projectPath } from '../lib/router.svelte.js';
  import { markdownToText, renderMarkdown } from '../lib/markdown.js';
  import { absoluteTime, relativeTime } from '../lib/format.js';

  let { repository, canManage = false, tag = '' } = $props();

  // 发行列表。
  let releases = $state([]);
  // 标签列表，供新建时选择。
  let tags = $state([]);
  let loading = $state(true);
  let error = $state('');
  // 提交中的错误提示。
  let actionError = $state('');
  let saving = $state(false);
  // 编辑弹窗开关与表单。
  let editorOpen = $state(false);
  let editing = $state(null);
  let form = $state({ tag_name: '', name: '', body: '', is_prerelease: false, is_draft: false });

  // 当前查看的发行，地址携带标签时为详情视图。
  const current = $derived(tag ? releases.find((item) => item.tag_name === tag) : null);

  // 列表摘要与详情正文的渲染结果，异步生成。
  let excerpts = $state({});
  let bodyHtml = $state('');

  $effect(() => {
    // 发行列表变化时批量生成纯文本摘要。
    const list = releases.filter((release) => release.body);
    let alive = true;
    excerpts = {};

    Promise.all(
      list.map(async (release) => [release.tag_name, await markdownToText(release.body)]),
    )
      .then((pairs) => alive && (excerpts = Object.fromEntries(pairs)))
      .catch(() => {});

    return () => {
      alive = false;
    };
  });

  $effect(() => {
    // 详情正文随当前发行变化重新渲染。
    const body = current?.body ?? '';
    let alive = true;
    bodyHtml = '';
    if (!body) return;

    renderMarkdown(body)
      .then((html) => alive && (bodyHtml = html))
      .catch(() => {});

    return () => {
      alive = false;
    };
  });

  /// 提取发行说明的纯文本摘要，避免列表里出现 Markdown 记号。
  function excerpt(body, tagName) {
    // 摘要尚未渲染完成时回退为空串。
    return body ? excerpts[tagName] ?? '' : '';
  }

  /// 重新读取发行与标签。
  async function reload(signal) {
    loading = true;
    error = '';
    try {
      const [list, tagList] = await Promise.all([
        api.releases(repository.owner, repository.name, signal),
        api.tags(repository.owner, repository.name, signal),
      ]);
      releases = list;
      tags = tagList;
    } catch (cause) {
      if (cause.name === 'AbortError') return;
      error = cause.message;
    } finally {
      loading = false;
    }
  }

  /// 打开发行编辑器，传入发行表示编辑。
  function openEditor(release = null) {
    actionError = '';
    editing = release;
    form = release
      ? {
          tag_name: release.tag_name,
          name: release.name,
          body: release.body,
          is_prerelease: release.is_prerelease,
          is_draft: release.is_draft,
        }
      : {
          tag_name: tags[0]?.name || '',
          name: '',
          body: '',
          is_prerelease: false,
          is_draft: false,
        };
    editorOpen = true;
  }

  /// 保存发行，新建与更新走不同接口。
  async function save() {
    saving = true;
    actionError = '';
    try {
      const payload = {
        name: form.name,
        body: form.body,
        is_prerelease: form.is_prerelease,
        is_draft: form.is_draft,
      };
      if (editing) {
        await api.updateRelease(repository.owner, repository.name, editing.tag_name, payload);
      } else {
        await api.createRelease(repository.owner, repository.name, {
          ...payload,
          tag_name: form.tag_name,
        });
      }
      editorOpen = false;
      await reload();
    } catch (cause) {
      actionError = cause.message;
    } finally {
      saving = false;
    }
  }

  /// 删除发行并回到列表。
  async function remove(release) {
    if (!confirm(`删除发行 ${release.tag_name}？标签本身不受影响。`)) return;
    actionError = '';
    try {
      await api.deleteRelease(repository.owner, repository.name, release.tag_name);
      location.href = projectPath(repository.owner, repository.name, 'releases');
    } catch (cause) {
      actionError = cause.message;
    }
  }

  $effect(() => {
    const repoId = repository.id;
    if (!repoId) return;
    const controller = new AbortController();
    reload(controller.signal);
    return () => controller.abort();
  });
</script>

{#snippet releaseBadges(release)}
  {#if release.is_draft}
    <span class="badge border-line-soft bg-surface-muted text-ink-500">草稿</span>
  {/if}
  {#if release.is_prerelease}
    <span class="badge border-warning-line bg-warning-soft text-warning-strong">预发布</span>
  {/if}
{/snippet}

{#if loading}
  <div class="space-y-3">
    {#each Array(3) as _, index (index)}
      <div class="surface-card px-4 py-4">
        <div class="h-4 w-40 animate-pulse rounded bg-surface-strong"></div>
      </div>
    {/each}
  </div>
{:else if error}
  <div class="rounded-lg border border-line-soft px-5 py-10 text-center">
    <p class="text-[14px] font-medium">无法读取发行</p>
    <p class="mt-1 text-[13px] text-ink-500">{error}</p>
  </div>
{:else if tag}
  {#if !current}
    <div class="rounded-lg border border-line-soft px-5 py-14 text-center">
      <p class="text-[14px] font-medium">发行不存在</p>
      <p class="mt-1 text-[13px] text-ink-500">标签 {tag} 还没有发行记录。</p>
      <a href={projectPath(repository.owner, repository.name, 'releases')} class="btn btn-secondary mt-5">
        返回发行列表
      </a>
    </div>
  {:else}
    <a
      href={projectPath(repository.owner, repository.name, 'releases')}
      class="mb-3 inline-flex items-center gap-1 text-[12.5px] text-ink-500 transition-colors hover:text-brand-700"
    >
      <Icon name="chevron-left" size={12} />全部发行
    </a>

    <article class="surface-card px-5 py-5 sm:px-6">
      <header class="flex flex-wrap items-center gap-2">
        <h2 class="text-[18px] font-semibold text-ink-900">{current.name}</h2>
        {@render releaseBadges(current)}
        {#if canManage}
          <div class="ml-auto flex items-center gap-2">
            <button type="button" class="btn btn-secondary btn-sm" onclick={() => openEditor(current)}>
              编辑
            </button>
            <button type="button" class="btn btn-ghost btn-sm" onclick={() => remove(current)}>
              删除
            </button>
          </div>
        {/if}
      </header>

      <p class="mt-1.5 flex flex-wrap items-center gap-x-2 gap-y-1 text-[12.5px] text-ink-500">
        <a
          href={projectPath(repository.owner, repository.name, 'code', { ref: current.tag_name })}
          class="inline-flex items-center gap-1 font-mono text-brand-700 hover:text-brand-600"
        >
          <Icon name="tag" size={12} />{current.tag_name}
        </a>
        <a
          href={projectPath(repository.owner, repository.name, 'commit', { path: current.tag_name })}
          class="font-medium text-brand-700 hover:underline"
        >
          改动
        </a>
        <span>·</span>
        <span>{current.author}</span>
        <span>发布于</span>
        <span title={absoluteTime(current.created_at)}>{relativeTime(current.created_at)}</span>
      </p>

      {#if actionError}
        <p class="mt-3 rounded-md bg-danger-soft px-3 py-2 text-[12.5px] text-danger">{actionError}</p>
      {/if}

      {#if current.body}
        <div class="markdown-body mt-4">{@html bodyHtml}</div>
      {:else}
        <p class="mt-4 text-[13px] text-ink-400">这个发行还没有说明。</p>
      {/if}
    </article>
  {/if}
{:else}
  <div class="mb-3 flex items-center justify-between">
    <h2 class="text-[14px] font-semibold">发行</h2>
    <div class="flex items-center gap-3">
      <span class="text-[12px] text-ink-400">{releases.length} 个发行</span>
      {#if canManage}
        <button type="button" class="btn btn-primary btn-sm" onclick={() => openEditor()}>
          新建发行
        </button>
      {/if}
    </div>
  </div>

  {#if actionError}
    <p class="mb-3 rounded-md bg-danger-soft px-3 py-2 text-[12.5px] text-danger">{actionError}</p>
  {/if}

  {#if releases.length === 0}
    <div class="rounded-lg border border-line-soft px-5 py-14 text-center">
      <p class="text-[14px] font-medium">暂无发行</p>
      <p class="mt-1 text-[13px] text-ink-500">
        标签用于标记代码快照，发行用来记录这个快照对应的版本说明。
      </p>
    </div>
  {:else}
    <ul class="space-y-3">
      {#each releases as release (release.tag_name)}
        <li class="surface-card px-5 py-4">
          <div class="flex flex-wrap items-center gap-2">
            <a
              href={projectPath(repository.owner, repository.name, 'releases', {
                tag: release.tag_name,
              })}
              class="text-[15px] font-semibold text-ink-900 transition-colors hover:text-brand-700"
            >
              {release.name}
            </a>
            {@render releaseBadges(release)}
            <span class="ml-auto text-[12px] text-ink-400" title={absoluteTime(release.created_at)}>
              {relativeTime(release.created_at)}
            </span>
          </div>
          <p class="mt-1 flex flex-wrap items-center gap-x-2 text-[12.5px] text-ink-500">
            <span class="inline-flex items-center gap-1 font-mono">
              <Icon name="tag" size={12} />{release.tag_name}
            </span>
            <span>·</span>
            <span>{release.author}</span>
          </p>
          {#if release.body}
            <p class="mt-2 line-clamp-2 text-[13px] leading-relaxed text-ink-600">
              {excerpt(release.body, release.tag_name)}
            </p>
          {/if}
        </li>
      {/each}
    </ul>
  {/if}
{/if}

{#if canManage}
  <Modal open={editorOpen} title={editing ? '编辑发行' : '新建发行'} onclose={() => (editorOpen = false)}>
    <form
      class="space-y-4"
      onsubmit={(event) => {
        event.preventDefault();
        save();
      }}
    >
      {#if !editing}
        <div class="grid gap-1.5">
          <label class="text-[12.5px] text-ink-500" for="release-tag">标签</label>
          {#if tags.length === 0}
            <p class="rounded-md bg-surface-muted px-3 py-2 text-[12.5px] text-ink-500">
              还没有标签，先用 git push 推送一个标签。
            </p>
          {:else}
            <select id="release-tag" class="input" bind:value={form.tag_name}>
              {#each tags as item (item.name)}
                <option value={item.name}>{item.name}</option>
              {/each}
            </select>
          {/if}
        </div>
      {/if}

      <div class="grid gap-1.5">
        <label class="text-[12.5px] text-ink-500" for="release-name">标题</label>
        <input
          id="release-name"
          class="input"
          bind:value={form.name}
          placeholder={editing ? editing.tag_name : '留空则使用标签名'}
        />
      </div>

      <div class="grid gap-1.5">
        <label class="text-[12.5px] text-ink-500" for="release-body">说明</label>
        <textarea
          id="release-body"
          class="input min-h-40 resize-y font-mono text-[12.5px]"
          bind:value={form.body}
          placeholder="支持 Markdown"
        ></textarea>
      </div>

      <div class="flex flex-wrap gap-4 text-[12.5px] text-ink-600">
        <label class="flex items-center gap-2">
          <input type="checkbox" class="accent-brand-500" bind:checked={form.is_prerelease} />
          预发布
        </label>
        <label class="flex items-center gap-2">
          <input type="checkbox" class="accent-brand-500" bind:checked={form.is_draft} />
          草稿
        </label>
      </div>

      {#if actionError}
        <p class="rounded-md bg-danger-soft px-3 py-2 text-[12.5px] text-danger">{actionError}</p>
      {/if}

      <div class="flex justify-end gap-2 pt-1">
        <button type="button" class="btn btn-secondary btn-sm" onclick={() => (editorOpen = false)}>
          取消
        </button>
        <button
          type="submit"
          class="btn btn-primary btn-sm"
          disabled={saving || (!editing && !form.tag_name)}
        >
          {saving ? '保存中…' : '保存'}
        </button>
      </div>
    </form>
  </Modal>
{/if}
