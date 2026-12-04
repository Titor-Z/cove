<script>
  // 个人资料页：头像工坊，支持风格、种子、细节选项与上传图片。
  import Avatar from '../components/Avatar.svelte';
  import Icon from '../components/Icon.svelte';
  import PageHeader from '../components/PageHeader.svelte';
  import { api } from '../lib/api.js';
  import { applyUser, session } from '../lib/session.svelte.js';
  import { relativeTime } from '../lib/format.js';
  import { saveTheme } from '../lib/theme.svelte.js';
  import { AVATAR_STYLES, BACKGROUND_COLORS, optionLabel } from '../lib/avatar-styles.js';

  // 每个分类一页展示的候选数量。
  const PAGE_SIZE = 8;

  // 组件挂载时的头像快照，用作表单初始值。
  const startingAvatar = session.user?.avatar ?? { kind: 'initials' };
  const startingOptions = startingAvatar.options ?? {};
  let initial = $derived(session.user?.avatar ?? { kind: 'initials' });

  // 当前头像方式：initials、generated 或 upload。
  let mode = $state(startingAvatar.kind);
  // 当前生成风格标识。
  let style = $state(startingAvatar.kind === 'generated' ? startingAvatar.style : 'adventurer');
  // 当前生成种子。
  let seed = $state(startingAvatar.kind === 'generated' ? startingAvatar.seed : randomSeed());
  // 当前风格的细节选项。
  let options = $state({ ...startingOptions });
  // 新上传图片的 data URL。
  let uploadData = $state('');
  // 保存状态。
  let saving = $state(false);
  // 错误提示。
  let error = $state('');
  // 成功提示。
  let notice = $state('');
  // 细节面板是否展开。
  let details = $state(false);
  // 当前风格各分类的可选值。
  let values = $state({});
  // 各分类当前分页。
  let pages = $state({});
  // 文件选择框引用。
  let fileInput;

  // 当前风格配置。
  const currentStyle = $derived(
    AVATAR_STYLES.find((item) => item.id === style) ?? AVATAR_STYLES[0],
  );

  // 当前预览头像。
  function previewAvatar() {
    switch (mode) {
      case 'generated':
        return { kind: 'generated', style, seed, options };
      case 'upload':
        return uploadData ? { kind: 'upload', url: uploadData } : initial;
      default:
        return { kind: 'initials' };
    }
  }

  // 预览头像。
  const previewUser = $derived({
    username: session.user?.username ?? '',
    avatar: previewAvatar(),
  });

  // 当前要保存的请求体。
  function currentPayload() {
    switch (mode) {
      case 'generated':
        return { kind: 'generated', style, seed, options };
      case 'upload':
        return { kind: 'upload', data_url: uploadData };
      default:
        return { kind: 'initials' };
    }
  }

  /// 把选项对象转换为稳定签名，用于比较是否修改。
  function optionSignature(source) {
    const keys = Object.keys(source).sort();
    return JSON.stringify(keys.map((key) => [key, source[key]]));
  }

  // 是否存在未保存修改。
  const changed = $derived(
    mode === 'initials'
      ? initial.kind !== 'initials'
      : mode === 'upload'
        ? Boolean(uploadData) || initial.kind !== 'upload'
        : initial.kind !== 'generated' ||
          initial.style !== style ||
          initial.seed !== seed ||
          optionSignature(initial.options ?? {}) !== optionSignature(options),
  );

  // 风格或细节面板打开时加载生成器与选项清单。
  $effect(() => {
    if (!details && mode !== 'generated') return;

    let cancelled = false;
    import('../lib/avatar-generator.js').then(({ styleOptionValues }) => {
      styleOptionValues(style, currentStyle.options).then((next) => {
        if (!cancelled) values = next;
      });
    });

    return () => {
      cancelled = true;
    };
  });

  /// 生成随机种子。
  function randomSeed() {
    return `${Math.random().toString(36).slice(2, 10)}${Date.now().toString(36).slice(-5)}`;
  }

  /// 切换生成模式并清空上传预览。
  function useGenerated() {
    mode = 'generated';
    uploadData = '';
  }

  /// 选择生成风格，保留背景色。
  function chooseStyle(nextStyle) {
    useGenerated();
    if (nextStyle === style) return;

    style = nextStyle;
    options = options.backgroundColor ? { backgroundColor: options.backgroundColor } : {};
    pages = {};
    values = {};
  }

  /// 输入种子。
  function editSeed() {
    useGenerated();
  }

  /// 换一个随机种子。
  function shuffle() {
    seed = randomSeed();
    useGenerated();
  }

  /// 恢复默认首字母头像。
  function reset() {
    mode = 'initials';
    uploadData = '';
  }

  /// 读取当前分类的可选值。
  function optionList(key) {
    return values[key]?.values ?? [];
  }

  /// 读取当前分类的类型。
  function optionKind(key) {
    return values[key]?.kind ?? 'none';
  }

  /// 读取当前分类的分页。
  function optionPage(key) {
    return pages[key] ?? 0;
  }

  /// 读取当前分类的分页总数。
  function pageCount(key) {
    return Math.max(1, Math.ceil(optionList(key).length / PAGE_SIZE));
  }

  /// 读取当前分类当前页的候选值。
  function visibleValues(key) {
    const start = optionPage(key) * PAGE_SIZE;
    return optionList(key).slice(start, start + PAGE_SIZE);
  }

  /// 切换分类分页。
  function turnPage(key, step) {
    const count = pageCount(key);
    pages = { ...pages, [key]: (optionPage(key) + step + count) % count };
  }

  /// 读取当前选中的选项值。
  function selectedValue(key) {
    const value = options[key];
    return Array.isArray(value) ? value[0] : value;
  }

  /// 设置单个选项。
  ///
  /// DiceBear 的枚举与颜色选项是集合属性，必须存为数组；
  /// 传裸字符串会被逐字符解析，导致该风格的其他图层变成空白。
  function setOption(key, value) {
    const stored = values[key]?.multiple ? [value] : value;
    options = { ...options, [key]: stored };
    useGenerated();
  }

  /// 随机当前分类。
  function randomOption(key) {
    const list = optionList(key);
    if (!list.length) return;
    setOption(key, list[Math.floor(Math.random() * list.length)]);
  }

  /// 读取当前背景色。
  function backgroundColor() {
    const value = selectedValue('backgroundColor');
    return typeof value === 'string' ? value : '';
  }

  /// 设置背景色，传空字符串表示恢复风格默认。
  function setBackground(color) {
    if (!color) {
      const { backgroundColor: _, ...rest } = options;
      options = rest;
      useGenerated();
      return;
    }
    setOption('backgroundColor', color);
  }

  /// 读取并裁剪上传图片。
  async function handleFile(event) {
    const file = event.target.files?.[0];
    event.target.value = '';
    if (!file) return;

    if (!file.type.startsWith('image/')) {
      error = '请选择图片文件';
      return;
    }
    if (file.size > 8 * 1024 * 1024) {
      error = '图片不能超过 8 MB';
      return;
    }

    try {
      const bitmap = await createImageBitmap(file);
      const side = Math.min(bitmap.width, bitmap.height);
      const canvas = document.createElement('canvas');
      canvas.width = 256;
      canvas.height = 256;
      const context = canvas.getContext('2d');
      context.imageSmoothingQuality = 'high';
      context.drawImage(
        bitmap,
        (bitmap.width - side) / 2,
        (bitmap.height - side) / 2,
        side,
        side,
        0,
        0,
        256,
        256,
      );
      bitmap.close();

      let dataUrl = canvas.toDataURL('image/webp', 0.9);
      if (!dataUrl.startsWith('data:image/webp')) {
        dataUrl = canvas.toDataURL('image/png');
      }
      if (dataUrl.length > 280_000) {
        dataUrl = canvas.toDataURL('image/webp', 0.7);
      }

      uploadData = dataUrl;
      mode = 'upload';
      error = '';
    } catch {
      error = '图片读取失败，请换一张重试';
    }
  }

  /// 保存头像。
  async function save() {
    saving = true;
    error = '';

    try {
      const data = await api.updateAvatar(currentPayload());
      applyUser(data);
      uploadData = '';
      notice = '头像已更新';
      setTimeout(() => (notice = ''), 3000);
    } catch (cause) {
      error = cause.message;
    } finally {
      saving = false;
    }
  }

  // 主题选项。
  const THEME_OPTIONS = [
    { value: 'auto', label: '自动', icon: 'settings' },
    { value: 'light', label: '亮色', icon: 'sun' },
    { value: 'dark', label: '暗色', icon: 'moon' },
  ];

  // 资料页分区标签。
  const TABS = [
    { id: 'profile', label: '个人信息' },
    { id: 'avatar', label: '头像' },
  ];

  // 当前分区。
  let tab = $state('profile');

  // 当前选中的主题。
  let themeMode = $state(session.user?.theme ?? 'auto');
  // 主题保存状态。
  let themeSaving = $state(false);
  // 主题错误提示。
  let themeError = $state('');

  // 顶栏切换或账号同步后，保持资料页选择一致。
  $effect(() => {
    if (!themeSaving && session.user?.theme) {
      themeMode = session.user.theme;
    }
  });

  /// 选择并保存主题。
  async function chooseTheme(value) {
    if (themeSaving || themeMode === value) return;
    const previous = themeMode;
    themeMode = value;
    themeSaving = true;
    themeError = '';

    try {
      const data = await saveTheme(value);
      applyUser(data);
      themeMode = data.theme;
    } catch (cause) {
      themeMode = previous;
      saveTheme(previous).catch(() => {});
      themeError = cause.message;
    } finally {
      themeSaving = false;
    }
  }

  // 提交邮箱列表。
  let emails = $state([]);
  // 邮箱加载状态。
  let emailLoading = $state(true);
  // 邮箱操作错误提示。
  let emailError = $state('');
  // 新增邮箱输入。
  let newEmail = $state('');
  // 新增邮箱保存状态。
  let addingEmail = $state(false);

  /// 加载提交邮箱列表。
  async function loadEmails() {
    emailLoading = true;
    try {
      emails = await api.listEmails();
    } catch (cause) {
      emailError = cause.message;
    } finally {
      emailLoading = false;
    }
  }

  $effect(() => {
    loadEmails();
  });

  /// 新增提交邮箱。
  async function addEmail() {
    if (!newEmail.trim() || addingEmail) return;
    addingEmail = true;
    emailError = '';

    try {
      await api.addEmail({ email: newEmail.trim() });
      newEmail = '';
      await loadEmails();
      const data = await api.me();
      if (data.user) applyUser(data.user);
    } catch (cause) {
      emailError = cause.message;
    } finally {
      addingEmail = false;
    }
  }

  /// 设为主邮箱。
  async function setPrimary(item) {
    emailError = '';
    try {
      applyUser(await api.setPrimaryEmail(item.id));
      await loadEmails();
    } catch (cause) {
      emailError = cause.message;
    }
  }

  /// 删除非主邮箱。
  async function removeEmail(item) {
    emailError = '';
    try {
      await api.deleteEmail(item.id);
      await loadEmails();
    } catch (cause) {
      emailError = cause.message;
    }
  }

</script>

<div>
  <PageHeader title="个人资料" description="账号信息、提交邮箱与头像。" />

  <div class="border-b border-line-soft px-5 sm:px-7">
    <nav class="-mb-px flex gap-1" aria-label="个人资料分区">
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

  <div class="px-5 py-6 sm:px-7">
    {#if tab === 'profile'}
      <div class="grid items-start gap-4 lg:grid-cols-[300px_minmax(0,1fr)]">
        <aside class="lg:sticky lg:top-20">
          <section class="card overflow-hidden">
            <div class="flex flex-col items-center px-5 pb-5 pt-7">
              <Avatar user={session.user} size={96} />
              <p class="mt-4 max-w-full truncate text-[16px] font-semibold">
                {session.user?.username}
              </p>
              <p class="mt-0.5 max-w-full truncate text-[12.5px] text-ink-400">
                {session.user?.email || '未绑定邮箱'}
              </p>
              <div class="mt-2 flex items-center gap-2 text-[11.5px] text-ink-400">
                {#if session.user?.is_admin}
                  <span class="badge border-brand-200 bg-brand-50 text-brand-700">管理员</span>
                {/if}
                <span>加入于 {relativeTime(session.user?.created_at)}</span>
              </div>
            </div>
          </section>
        </aside>

        <div class="space-y-4">
          <section class="card overflow-hidden">
            <div class="flex items-center justify-between border-b border-line-soft bg-surface-muted px-4 py-2.5">
              <h2 class="text-[13px] font-semibold">账号信息</h2>
            </div>
            <dl class="divide-y divide-line-faint text-[13px]">
              <div class="flex items-center gap-4 px-5 py-3.5">
                <dt class="w-20 shrink-0 text-ink-400">用户名</dt>
                <dd class="min-w-0 flex-1 truncate font-medium">{session.user?.username}</dd>
              </div>
              <div class="flex items-center gap-4 px-5 py-3.5">
                <dt class="w-20 shrink-0 text-ink-400">主邮箱</dt>
                <dd class="min-w-0 flex-1 truncate">{session.user?.email || '未绑定'}</dd>
              </div>
              <div class="flex items-center gap-4 px-5 py-3.5">
                <dt class="w-20 shrink-0 text-ink-400">角色</dt>
                <dd class="min-w-0 flex-1">{session.user?.is_admin ? '管理员' : '成员'}</dd>
              </div>
              <div class="flex items-center gap-4 px-5 py-3.5">
                <dt class="w-20 shrink-0 text-ink-400">加入时间</dt>
                <dd class="min-w-0 flex-1">{relativeTime(session.user?.created_at)}</dd>
              </div>
            </dl>
            <p class="border-t border-line-faint px-5 py-3 text-[11.5px] leading-relaxed text-ink-400">
              提交邮箱用于把本地 Git 提交关联到该账号。通过该账号推送代码时，未被占用的作者邮箱会自动绑定。
            </p>
          </section>

          <section class="card overflow-hidden">
            <div class="flex items-center justify-between border-b border-line-soft bg-surface-muted px-4 py-2.5">
              <div class="flex items-center gap-2">
                <h2 class="text-[13px] font-semibold">提交邮箱</h2>
                {#if !emailLoading}
                  <span class="text-[11.5px] text-ink-400">{emails.length} 个</span>
                {/if}
              </div>
            </div>

            <form class="flex gap-2 px-4 py-3" onsubmit={(event) => (event.preventDefault(), addEmail())}>
              <input
                class="input flex-1"
                type="email"
                bind:value={newEmail}
                placeholder="name@example.com"
                maxlength="254"
                aria-label="新增提交邮箱"
              />
              <button
                type="submit"
                class="btn btn-secondary shrink-0"
                disabled={addingEmail || !newEmail.trim()}
              >
                <Icon name="plus" size={13} />
                {addingEmail ? '添加中…' : '添加'}
              </button>
            </form>

            {#if emailLoading}
              <div class="border-t border-line-faint px-5 py-3">
                <div class="h-4 w-48 animate-pulse rounded bg-surface-strong"></div>
              </div>
            {:else if emails.length === 0}
              <p class="border-t border-line-faint px-5 py-3 text-[12.5px] text-ink-400">
                还没有绑定邮箱，本地 Git 提交将无法关联到该账号。
              </p>
            {:else}
              <ul class="divide-y divide-line-faint border-t border-line-faint">
                {#each emails as item (item.id)}
                  <li class="flex items-center gap-3 px-5 py-3">
                    <Icon name="mail" size={14} class="shrink-0 text-ink-400" />
                    <span class="min-w-0 flex-1 truncate font-mono text-[12.5px]">{item.email}</span>
                    {#if item.is_primary}
                      <span class="badge border-brand-200 bg-brand-50 text-brand-700">主邮箱</span>
                    {:else}
                      <button
                        type="button"
                        class="text-[11.5px] text-ink-500 transition-colors hover:text-brand-700"
                        onclick={() => setPrimary(item)}
                      >
                        设为主邮箱
                      </button>
                      <button
                        type="button"
                        class="text-[11.5px] text-danger transition-colors hover:opacity-80"
                        onclick={() => removeEmail(item)}
                      >
                        删除
                      </button>
                    {/if}
                  </li>
                {/each}
              </ul>
            {/if}

            {#if emailError}
              <p class="border-t border-line-faint px-5 py-2.5 text-[12px] text-danger">{emailError}</p>
            {/if}
            <p class="border-t border-line-faint px-5 py-2.5 text-[11px] text-ink-400">
              通过该账号推送代码时，未被占用的作者邮箱会自动绑定。
            </p>
          </section>

          <section class="card overflow-hidden">
            <div class="flex items-center justify-between border-b border-line-soft bg-surface-muted px-4 py-2.5">
              <h2 class="text-[13px] font-semibold">外观</h2>
              {#if themeSaving}
                <span class="text-[11.5px] text-ink-400">保存中…</span>
              {/if}
            </div>
            <div class="grid grid-cols-3 gap-2 p-4">
              {#each THEME_OPTIONS as option (option.value)}
                <button
                  type="button"
                  class="flex flex-col items-center gap-2 rounded-md border px-3 py-3 text-[12.5px] transition {themeMode ===
                  option.value
                    ? 'border-brand-500 bg-brand-50 font-medium text-brand-700'
                    : 'border-line-strong text-ink-500 hover:border-line-hover hover:bg-surface-muted'}"
                  onclick={() => chooseTheme(option.value)}
                  aria-pressed={themeMode === option.value}
                >
                  <Icon name={option.icon} size={17} />
                  {option.label}
                </button>
              {/each}
            </div>
            {#if themeError}
              <p class="border-t border-line-faint px-5 py-2.5 text-[12px] text-danger">{themeError}</p>
            {/if}
          </section>
        </div>
      </div>
    {:else if tab === 'avatar'}
      <div class="grid items-start gap-4 lg:grid-cols-[300px_minmax(0,1fr)]">
        <aside class="lg:sticky lg:top-20">
          <section class="card overflow-hidden">
            <div class="flex flex-col items-center px-5 pb-5 pt-7">
              <Avatar user={previewUser} size={112} />
              <p class="mt-4 max-w-full truncate text-[16px] font-semibold">
                {session.user?.username}
              </p>
              <p class="mt-0.5 max-w-full truncate text-[12.5px] text-ink-400">
                {session.user?.email || '未设置邮箱'}
              </p>
              <div class="mt-2 flex items-center gap-2 text-[11.5px] text-ink-400">
                {#if session.user?.is_admin}
                  <span class="badge border-brand-200 bg-brand-50 text-brand-700">管理员</span>
                {/if}
                <span>加入于 {relativeTime(session.user?.created_at)}</span>
              </div>
            </div>

            <div class="border-t border-line-soft px-5 py-4">
              <label class="label" for="avatar-seed">种子</label>
              <div class="flex gap-2">
                <input
                  id="avatar-seed"
                  class="input flex-1"
                  bind:value={seed}
                  oninput={editSeed}
                  maxlength="64"
                  placeholder="文字决定头像"
                />
                <button
                  type="button"
                  class="btn btn-secondary shrink-0 px-3"
                  onclick={shuffle}
                  title="换一个"
                  aria-label="换一个随机头像"
                >
                  <Icon name="history" size={14} />
                </button>
              </div>

              <div class="mt-3 grid grid-cols-2 gap-2">
                <button type="button" class="btn btn-secondary" onclick={() => (details = !details)}>
                  <Icon name="settings" size={14} /> 细节
                </button>
                <button type="button" class="btn btn-ghost" onclick={reset}>恢复默认</button>
              </div>
            </div>

            <div class="border-t border-line-soft px-5 py-4">
              <input
                bind:this={fileInput}
                type="file"
                accept="image/png,image/jpeg,image/webp"
                class="hidden"
                onchange={handleFile}
              />
              <button
                type="button"
                class="btn btn-secondary w-full"
                onclick={() => fileInput?.click()}
              >
                <Icon name="file" size={14} /> 上传图片
              </button>
              <p class="mt-2 text-[11px] leading-relaxed text-ink-400">
                PNG、JPEG、WebP，自动裁剪为 256×256。
              </p>
            </div>

            <div class="border-t border-line-soft px-5 py-4">
              <button
                type="button"
                class="btn btn-primary w-full"
                disabled={!changed || saving}
                onclick={save}
              >
                {saving ? '保存中…' : '保存头像'}
              </button>
              {#if error}
                <p class="mt-3 rounded-md bg-danger-soft px-3 py-2 text-[12px] text-danger">{error}</p>
              {/if}
              {#if notice}
                <p
                  class="mt-3 flex items-center gap-1.5 rounded-md bg-success-soft px-3 py-2 text-[12px] text-success-strong"
                >
                  <Icon name="check" size={13} /> {notice}
                </p>
              {/if}
            </div>
          </section>
        </aside>

        <div class="space-y-4">
          <section class="card overflow-hidden">
            <div class="flex items-center justify-between border-b border-line-soft bg-surface-muted px-4 py-2.5">
              <h2 class="text-[13px] font-semibold">风格</h2>
              <span class="text-[11.5px] text-ink-400">{AVATAR_STYLES.length} 种</span>
            </div>

            <div class="grid grid-cols-4 gap-2 p-4 sm:grid-cols-6 sm:p-5">
              {#each AVATAR_STYLES as item (item.id)}
                <button
                  type="button"
                  class="group flex flex-col items-center gap-2 rounded-md border px-1 py-3 transition {mode ===
                  'generated' && style === item.id
                    ? 'border-brand-500 bg-brand-50'
                    : 'border-line-strong hover:border-line-hover hover:bg-surface-muted'}"
                  onclick={() => chooseStyle(item.id)}
                  aria-pressed={mode === 'generated' && style === item.id}
                  title={item.creator}
                >
                  <Avatar
                    user={{
                      username: session.user?.username,
                      avatar: {
                        kind: 'generated',
                        style: item.id,
                        seed,
                        options:
                          item.id === style
                            ? options
                            : options.backgroundColor
                              ? { backgroundColor: options.backgroundColor }
                              : {},
                      },
                    }}
                    size={46}
                  />
                  <span class="text-[11.5px] text-ink-500 group-hover:text-ink-800">{item.name}</span>
                </button>
              {/each}
            </div>
          </section>

          <section class="card overflow-hidden">
            <button
              type="button"
              class="flex w-full items-center justify-between bg-surface-muted px-4 py-2.5 text-left"
              onclick={() => (details = !details)}
              aria-expanded={details}
            >
              <h2 class="text-[13px] font-semibold">细节</h2>
              <span class="flex items-center gap-1 text-[12px] text-ink-400">
                {details ? '收起' : '展开'}
                <Icon
                  name="chevron-down"
                  size={14}
                  class="transition {details ? 'rotate-180' : ''}"
                />
              </span>
            </button>

            {#if details}
              <div class="border-t border-line-faint px-5 py-4">
                <div class="mb-2.5 flex items-center justify-between">
                  <span class="text-[12.5px] font-medium text-ink-700">背景</span>
                  <span class="text-[11px] text-ink-400">{backgroundColor() || '默认'}</span>
                </div>
                <div class="flex flex-wrap items-center gap-1.5">
                  <button
                    type="button"
                    class="grid h-6 w-6 place-items-center rounded-md border {backgroundColor() === ''
                      ? 'border-brand-400 ring-1 ring-brand-300'
                      : 'border-line-soft'}"
                    style="background:linear-gradient(135deg,#fff 44%,#ececf2 44%,#ececf2 56%,#fff 56%)"
                    title="无背景"
                    aria-label="无背景"
                    onclick={() => setBackground('')}
                  >
                    {#if backgroundColor() === ''}
                      <Icon name="check" size={11} class="text-ink-500" />
                    {/if}
                  </button>

                  {#each BACKGROUND_COLORS as color (color)}
                    <button
                      type="button"
                      class="grid h-6 w-6 place-items-center rounded-md border transition {backgroundColor() ===
                      color
                        ? 'border-brand-400 ring-1 ring-brand-300'
                        : 'border-line-soft hover:scale-105'}"
                      style="background:#{color}"
                      title="背景色 #{color}"
                      aria-label="背景色 #{color}"
                      onclick={() => setBackground(color)}
                    >
                      {#if backgroundColor() === color}
                        <Icon
                          name="check"
                          size={11}
                          class={color === '111827' ? 'text-white' : 'text-ink-600'}
                        />
                      {/if}
                    </button>
                  {/each}

                  <label
                    class="relative grid h-6 w-6 cursor-pointer place-items-center overflow-hidden rounded-md border border-line-soft"
                    title="自定义背景色"
                    style="background:conic-gradient(#fca5a5,#fcd34d,#86efac,#7dd3fc,#c4b5fd,#fca5a5)"
                  >
                    <input
                      type="color"
                      class="absolute inset-0 cursor-pointer opacity-0"
                      aria-label="自定义背景色"
                      value={`#${backgroundColor() || 'ffffff'}`}
                      oninput={(event) => setBackground(event.currentTarget.value.slice(1))}
                    />
                  </label>
                </div>

                {#each currentStyle.options as key (key)}
                  <div class="border-t border-line-faint px-5 py-4">
                    <div class="mb-2.5 flex items-center justify-between">
                      <span class="text-[12.5px] font-medium text-ink-700">
                        {optionLabel(style, key)}
                      </span>
                      <div class="flex items-center gap-0.5">
                        {#if optionKind(key) === 'enum' && pageCount(key) > 1}
                          <button
                            type="button"
                            class="grid h-6 w-6 place-items-center rounded text-ink-400 hover:bg-surface-inset hover:text-ink-700"
                            aria-label="上一组"
                            onclick={() => turnPage(key, -1)}
                          >
                            <Icon name="chevron-left" size={12} />
                          </button>
                          <span class="min-w-7 text-center text-[10.5px] tabular-nums text-ink-400">
                            {optionPage(key) + 1}/{pageCount(key)}
                          </span>
                          <button
                            type="button"
                            class="grid h-6 w-6 place-items-center rounded text-ink-400 hover:bg-surface-inset hover:text-ink-700"
                            aria-label="下一组"
                            onclick={() => turnPage(key, 1)}
                          >
                            <Icon name="chevron-right" size={12} />
                          </button>
                        {/if}
                        <button
                          type="button"
                          class="ml-1 grid h-6 w-6 place-items-center rounded text-ink-400 hover:bg-surface-inset hover:text-ink-700"
                          title={`随机${optionLabel(style, key)}`}
                          aria-label={`随机${optionLabel(style, key)}`}
                          onclick={() => randomOption(key)}
                        >
                          <Icon name="history" size={12} />
                        </button>
                      </div>
                    </div>

                    {#if optionKind(key) === 'color'}
                      <div class="flex flex-wrap gap-1.5">
                        {#each optionList(key) as value (value)}
                          <button
                            type="button"
                            class="grid h-6 w-6 place-items-center rounded-md border transition {selectedValue(
                              key,
                            ) === value
                              ? 'border-brand-400 ring-1 ring-brand-300'
                              : 'border-line-soft hover:scale-105'}"
                            style="background:#{value}"
                            title="#{value}"
                            aria-label="{optionLabel(style, key)} #{value}"
                            onclick={() => setOption(key, value)}
                          >
                            {#if selectedValue(key) === value}
                              <Icon
                                name="check"
                                size={11}
                                class={value === '111827' ? 'text-white' : 'text-ink-600'}
                              />
                            {/if}
                          </button>
                        {/each}
                      </div>
                    {:else}
                      <div class="grid grid-cols-5 gap-1.5 sm:grid-cols-8">
                        {#each visibleValues(key) as value (value)}
                          <button
                            type="button"
                            class="grid aspect-square place-items-center rounded-md border transition {selectedValue(
                              key,
                            ) === value
                              ? 'border-brand-500 bg-brand-50'
                              : 'border-line-strong hover:border-line-hover hover:bg-surface-muted'}"
                            onclick={() => setOption(key, value)}
                            aria-pressed={selectedValue(key) === value}
                            title={value}
                          >
                            <Avatar
                              user={{
                                username: session.user?.username,
                                avatar: {
                                  kind: 'generated',
                                  style,
                                  seed,
                                  options: {
                                    ...options,
                                    [key]: values[key]?.multiple ? [value] : value,
                                  },
                                },
                              }}
                              size={34}
                            />
                          </button>
                        {/each}
                      </div>
                    {/if}
                  </div>
                {/each}

                <p class="border-t border-line-faint px-5 py-3 text-[11px] text-ink-400">
                  {currentStyle.name} · {currentStyle.creator} ·
                  <a href={currentStyle.licenseUrl} target="_blank" rel="noreferrer" class="link">
                    {currentStyle.license}
                  </a>
                </p>
              </div>
            {/if}
          </section>
        </div>
      </div>
    {/if}
  </div>
</div>
