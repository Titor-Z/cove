<script>
  // 仓库详情编辑弹窗：描述、主页与主题标签，对齐 GitHub 的编辑形态。
  import Icon from './Icon.svelte';
  import Modal from './Modal.svelte';
  import { api } from '../lib/api.js';

  let { open = false, repository, onclose = () => {}, onupdated = () => {} } = $props();

  // 表单字段，弹窗打开时从仓库同步。
  let description = $state('');
  let website = $state('');
  let topics = $state([]);
  let topicInput = $state('');
  let saving = $state(false);
  let error = $state('');

  // 每次打开都重置为当前仓库内容。
  $effect(() => {
    if (!open) return;
    description = repository.description;
    website = repository.website || '';
    topics = [...(repository.topics || [])];
    topicInput = '';
    error = '';
  });

  // 描述剩余可输入字符数。
  const remaining = $derived(512 - description.length);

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

  /// 保存并通知外层刷新仓库数据。
  async function save(event) {
    event.preventDefault();
    saving = true;
    error = '';

    try {
      const updated = await api.updateRepo(repository.owner, repository.name, {
        description: description.trim(),
        website: website.trim(),
        topics,
      });
      onupdated(updated);
      onclose();
    } catch (cause) {
      error = cause.message;
    } finally {
      saving = false;
    }
  }
</script>

<Modal {open} title="编辑项目详情" {onclose}>
  <form class="space-y-4" onsubmit={save}>
    <div class="space-y-1.5">
      <label class="text-[13px] font-medium" for="edit-description">描述</label>
      <textarea
        id="edit-description"
        class="input"
        rows="3"
        maxlength="512"
        bind:value={description}
        placeholder="补充这个仓库的用途"
      ></textarea>
      <p class="text-[11.5px] text-ink-400">还可以输入 {remaining} 个字符</p>
    </div>

    <div class="space-y-1.5">
      <label class="text-[13px] font-medium" for="edit-website">主页</label>
      <input
        id="edit-website"
        class="input"
        type="url"
        bind:value={website}
        placeholder="https://example.com"
      />
    </div>

    <div class="space-y-1.5">
      <label class="text-[13px] font-medium" for="edit-topics">主题</label>
      <div
        class="flex min-h-9 flex-wrap items-center gap-1.5 rounded-md border border-line-strong bg-surface px-2 py-1.5 focus-within:border-brand-500"
      >
        {#each topics as topic (topic)}
          <span
            class="flex items-center gap-1 rounded-full bg-brand-50 py-0.5 pl-2 pr-1 text-[11.5px] font-medium text-brand-700"
          >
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
          id="edit-topics"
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

    {#if error}
      <p class="rounded-md bg-danger-soft px-3 py-2 text-[12.5px] text-danger">{error}</p>
    {/if}

    <div class="flex justify-end gap-2 border-t border-line-faint pt-3">
      <button type="button" class="btn btn-secondary btn-sm" onclick={onclose} disabled={saving}>
        取消
      </button>
      <button type="submit" class="btn btn-primary btn-sm" disabled={saving}>
        {saving ? '保存中…' : '保存修改'}
      </button>
    </div>
  </form>
</Modal>
