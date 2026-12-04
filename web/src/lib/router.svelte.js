// 轻量前端路由：基于 History API，无第三方依赖。

/// 当前路径（含查询字符串），Svelte 5 rune 驱动视图更新。
export const router = $state({
  path: normalize(window.location.pathname + window.location.search),
});

/// 拼接非空查询参数。
function queryString(params) {
  const search = new URLSearchParams();
  for (const [key, value] of Object.entries(params)) {
    if (value) search.set(key, value);
  }
  const text = search.toString();
  return text ? `?${text}` : '';
}

/// 规范化路径，保证以 `/` 开头。
function normalize(path) {
  return path.startsWith('/') ? path : `/${path}`;
}

/// 跳转到指定地址。
export function navigate(to, { replace = false } = {}) {
  const target = normalize(to);
  if (target === router.path) {
    window.scrollTo({ top: 0 });
    return;
  }

  if (replace) {
    window.history.replaceState(null, '', target);
  } else {
    window.history.pushState(null, '', target);
  }

  router.path = target;
  window.scrollTo({ top: 0 });
}

/// 替换当前地址，不新增历史记录。
export function replace(to) {
  navigate(to, { replace: true });
}

/// 当前路径的查询参数。
export function queryOf(path = router.path) {
  return Object.fromEntries(new URL(path, window.location.origin).searchParams);
}

/// 解析路径为视图描述。
export function parseRoute(path = router.path) {
  const url = new URL(path, window.location.origin);
  const segments = url.pathname.split('/').filter(Boolean).map(decodeURIComponent);
  const query = Object.fromEntries(url.searchParams);

  if (segments.length === 0) {
    return { name: 'home', query };
  }

  if (segments.length === 1) {
    const [first] = segments;
    if (['login', 'register', 'new', 'tokens', 'admin', 'profile'].includes(first)) {
      return { name: first, query };
    }
    return { name: 'notFound', query };
  }

  // 两段路径即仓库首页。
  if (segments.length === 2) {
    const [owner, repo] = segments;
    return { name: 'project', owner, repo, view: 'code', path: '', ref: query.ref || '', query };
  }

  const [owner, repo, marker, view, ...rest] = segments;
  if (marker !== '-') {
    return { name: 'notFound', query };
  }

  if (!view) {
    return { name: 'project', owner, repo, view: 'code', path: '', ref: query.ref || '', query };
  }

  if (['tree', 'blob'].includes(view)) {
    return {
      name: 'project',
      owner,
      repo,
      view,
      path: rest.join('/'),
      ref: query.ref || '',
      query,
    };
  }

  if (view === 'commits') {
    return { name: 'project', owner, repo, view, path: '', ref: query.ref || '', query };
  }

  if (view === 'commit') {
    return {
      name: 'project',
      owner,
      repo,
      view,
      path: rest.join('/'),
      ref: query.ref || '',
      query,
    };
  }

  if (view === 'compare') {
    return {
      name: 'project',
      owner,
      repo,
      view,
      path: '',
      ref: query.ref || '',
      from: query.from || '',
      to: query.to || '',
      mergeBase: query.merge_base === '1' || query.merge_base === 'true',
      query,
    };
  }

  if (['branches', 'settings'].includes(view)) {
    return { name: 'project', owner, repo, view, path: '', ref: query.ref || '', query };
  }

  if (view === 'releases') {
    return {
      name: 'project',
      owner,
      repo,
      view,
      tag: rest.join('/'),
      path: '',
      ref: query.ref || '',
      query,
    };
  }

  return { name: 'notFound', query };
}

/// 拼接仓库内路径的地址。
export function projectPath(
  owner,
  repo,
  view = 'code',
  { path = '', ref = '', tag = '', from = '', to = '', mergeBase = false } = {},
) {
  const base = `/${encodeURIComponent(owner)}/${encodeURIComponent(repo)}`;
  if (view === 'code' && !path) {
    return ref ? `${base}?ref=${encodeURIComponent(ref)}` : base;
  }
  if (view === 'tree' || view === 'blob') {
    // 根目录用仓库首页地址，避免出现 /-/tree 这类冗余路径。
    if (view === 'tree' && !path) {
      return ref ? `${base}?ref=${encodeURIComponent(ref)}` : base;
    }
    const suffix = path ? `/${path.split('/').map(encodeURIComponent).join('/')}` : '';
    const prefix = `${base}/-/${view}${suffix}`;
    return ref ? `${prefix}?ref=${encodeURIComponent(ref)}` : prefix;
  }
  if (view === 'commit') {
    const suffix = path ? `/${path.split('/').map(encodeURIComponent).join('/')}` : '';
    const url = `${base}/-/commit${suffix}`;
    return ref ? `${url}?ref=${encodeURIComponent(ref)}` : url;
  }
  if (view === 'compare') {
    return `${base}/-/compare${queryString({
      from,
      to,
      ref,
      merge_base: mergeBase ? 'true' : '',
    })}`;
  }
  const prefix = view === 'code' ? base : `${base}/-/${view}`;
  const tagged =
    view === 'releases' && tag
      ? `${prefix}/${tag.split('/').map(encodeURIComponent).join('/')}`
      : prefix;
  return ref ? `${tagged}?ref=${encodeURIComponent(ref)}` : tagged;
}

/// 监听浏览器前进/后退与站内链接点击。
export function initRouter() {
  window.addEventListener('popstate', () => {
    router.path = normalize(window.location.pathname + window.location.search);
  });

  document.addEventListener('click', (event) => {
    // 只接管无修饰键的左键点击。
    if (event.defaultPrevented || event.button !== 0) return;
    if (event.metaKey || event.ctrlKey || event.shiftKey || event.altKey) return;

    const anchor = event.target.closest('a');
    if (!anchor) return;

    const href = anchor.getAttribute('href');
    if (!href || href.startsWith('#') || href.startsWith('mailto:') || href.startsWith('http')) {
      return;
    }
    if (anchor.target === '_blank' || anchor.hasAttribute('download')) return;

    event.preventDefault();
    navigate(href);
  });
}
