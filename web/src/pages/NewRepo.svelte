<script>
  // 新建仓库页。
  import Icon from '../components/Icon.svelte';
  import { api } from '../lib/api.js';
  import { session } from '../lib/session.svelte.js';
  import { meta } from '../lib/meta.svelte.js';
  import { navigate, projectPath } from '../lib/router.svelte.js';

  let name = $state('');
  let description = $state('');
  let visibility = $state(meta.defaultVisibility || 'private');
  let visibilityTouched = $state(false);
  let submitting = $state(false);
  let error = $state('');

  // 站点信息加载完成后应用默认可见性，用户已手动选择时不覆盖。
  $effect(() => {
    if (!visibilityTouched && !meta.loading) {
      visibility = meta.defaultVisibility;
    }
  });

  /// 创建仓库并跳转到仓库首页。
  async function submit(event) {
    event.preventDefault();
    submitting = true;
    error = '';

    try {
      const repository = await api.createRepo({
        name,
        description,
        visibility,
      });
      navigate(projectPath(repository.owner, repository.name, 'code'));
    } catch (cause) {
      error = cause.message;
      submitting = false;
    }
  }
</script>

<main class="mx-auto max-w-[640px] px-4 py-8 sm:px-6">
  <div class="rise">
    <a href="/" class="mb-4 inline-flex items-center gap-1 text-[12.5px] text-ink-400 hover:text-ink-700">
      <Icon name="chevron-left" size={13} />
      返回项目列表
    </a>

    <h1 class="text-[22px] font-semibold tracking-tight">新建项目</h1>
    <p class="mt-1 text-[13px] text-ink-500">创建后会生成一个空的裸仓库，等待首次推送。</p>

    <form class="card mt-5 space-y-5 p-6" onsubmit={submit}>
      <div>
        <label class="label" for="repo-name">项目名称</label>
        <div class="flex items-center overflow-hidden rounded-lg border border-line-strong bg-surface focus-within:border-brand-500 focus-within:ring-3 focus-within:ring-brand-500/15">
          <span class="shrink-0 border-r border-line bg-surface-muted px-3 py-2 text-[13px] text-ink-400">
            {session.user?.username || 'owner'} /
          </span>
          <input
            id="repo-name"
            class="h-[36px] w-full border-0 bg-transparent px-3 text-[14px] outline-none"
            bind:value={name}
            placeholder="my-project"
            autocomplete="off"
            required
          />
        </div>
        <p class="mt-1.5 text-[11.5px] text-ink-400">小写字母、数字、-、_ 与 .，可省略 .git 后缀。</p>
      </div>

      <div>
        <label class="label" for="repo-description">描述 <span class="font-normal text-ink-400">可选</span></label>
        <textarea
          id="repo-description"
          class="input"
          rows="3"
          bind:value={description}
          placeholder="这个项目解决什么问题？"
          maxlength="512"
        ></textarea>
      </div>

      <div>
        <span class="label">可见性</span>
        <div class="grid gap-2 sm:grid-cols-2">
          <label
            class="flex cursor-pointer items-start gap-3 rounded-lg border p-3 transition
              {visibility === 'private'
                ? 'border-brand-400 bg-brand-50/50 ring-1 ring-brand-400'
                : 'border-line-soft hover:border-line-hover'}"
          >
            <input type="radio" class="mt-1 accent-brand-500" value="private" bind:group={visibility} onchange={() => (visibilityTouched = true)} />
            <span>
              <span class="flex items-center gap-1.5 text-[13px] font-medium">
                <Icon name="lock" size={13} class="text-ink-400" /> 私有
              </span>
              <span class="mt-0.5 block text-[11.5px] leading-relaxed text-ink-400">
                仅自己可见，匿名用户无法读取。
              </span>
            </span>
          </label>

          <label
            class="flex cursor-pointer items-start gap-3 rounded-lg border p-3 transition
              {visibility === 'public'
                ? 'border-brand-400 bg-brand-50/50 ring-1 ring-brand-400'
                : 'border-line-soft hover:border-line-hover'}"
          >
            <input type="radio" class="mt-1 accent-brand-500" value="public" bind:group={visibility} onchange={() => (visibilityTouched = true)} />
            <span>
              <span class="flex items-center gap-1.5 text-[13px] font-medium">
                <Icon name="globe" size={13} class="text-ink-400" /> 公开
              </span>
              <span class="mt-0.5 block text-[11.5px] leading-relaxed text-ink-400">
                任何人都可以浏览与克隆。
              </span>
            </span>
          </label>
        </div>
      </div>

      {#if error}
        <p class="rounded-md bg-danger-soft px-3 py-2 text-[12.5px] text-danger">{error}</p>
      {/if}

      <div class="flex justify-end gap-2 border-t border-line-faint pt-4">
        <a href="/" class="btn btn-secondary">取消</a>
        <button type="submit" class="btn btn-primary" disabled={submitting}>
          {submitting ? '创建中…' : '创建项目'}
        </button>
      </div>
    </form>
  </div>
</main>
