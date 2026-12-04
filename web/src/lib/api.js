// 后端接口封装。
// 所有请求都携带同源 Cookie；失败时抛出带状态码的 ApiError，便于页面分支处理。

/// 接口错误。
export class ApiError extends Error {
  /// 构造错误。
  constructor(message, status, code) {
    super(message);
    this.name = 'ApiError';
    this.status = status;
    this.code = code;
  }
}

/// 发起请求并解析 JSON 响应。
async function request(path, { method = 'GET', body, signal } = {}) {
  const init = {
    method,
    credentials: 'same-origin',
    signal,
    headers: {},
  };

  if (body !== undefined) {
    init.headers['content-type'] = 'application/json';
    init.body = JSON.stringify(body);
  }

  const response = await fetch(path, init);
  const text = await response.text();
  let data = null;

  // 空响应或非 JSON 响应保持为 null，交给调用方判断。
  if (text) {
    try {
      data = JSON.parse(text);
    } catch {
      data = null;
    }
  }

  if (!response.ok) {
    const message = data?.error?.message || `请求失败（HTTP ${response.status}）`;
    throw new ApiError(message, response.status, data?.error?.code);
  }

  return data;
}

/// 构建查询字符串。
function withQuery(path, query) {
  const entries = Object.entries(query || {}).filter(
    ([, value]) => value !== undefined && value !== null && value !== '',
  );
  if (entries.length === 0) return path;
  const search = new URLSearchParams(entries);
  return `${path}?${search.toString()}`;
}

// 标签等可能包含斜杠的路径片段编码，逐段处理以保留层级。
const encodePath = (value) => String(value).split('/').map(encodeURIComponent).join('/');

// 仓库路径片段编码。
const repoBase = (owner, repo) =>
  `/api/repos/${encodeURIComponent(owner)}/${encodeURIComponent(repo)}`;

/// 所有后端接口。
export const api = {
  /// 当前登录用户。
  me: (signal) => request('/api/auth/me', { signal }),

  /// 站点公开信息。
  meta: (signal) => request('/api/meta', { signal }),

  /// 更新当前用户头像。
  updateAvatar: (payload) =>
    request('/api/profile/avatar', { method: 'PATCH', body: payload }),

  /// 更新当前用户界面主题。
  updateTheme: (payload) =>
    request('/api/profile/theme', { method: 'PATCH', body: payload }),

  /// SSH 公钥列表。
  listSshKeys: (signal) => request('/api/profile/ssh-keys', { signal }),

  /// 新增 SSH 公钥。
  addSshKey: (payload) =>
    request('/api/profile/ssh-keys', { method: 'POST', body: payload }),

  /// 删除 SSH 公钥。
  deleteSshKey: (id) =>
    request(`/api/profile/ssh-keys/${encodeURIComponent(id)}`, { method: 'DELETE' }),

  /// 提交邮箱列表。
  listEmails: (signal) => request('/api/profile/emails', { signal }),

  /// 新增提交邮箱。
  addEmail: (payload) => request('/api/profile/emails', { method: 'POST', body: payload }),

  /// 删除提交邮箱。
  deleteEmail: (id) =>
    request(`/api/profile/emails/${encodeURIComponent(id)}`, { method: 'DELETE' }),

  /// 设为主邮箱。
  setPrimaryEmail: (id) =>
    request(`/api/profile/emails/${encodeURIComponent(id)}`, {
      method: 'PATCH',
      body: { is_primary: true },
    }),

  /// 注册。
  register: (payload) => request('/api/auth/register', { method: 'POST', body: payload }),

  /// 登录。
  login: (payload) => request('/api/auth/login', { method: 'POST', body: payload }),

  /// 注销。
  logout: () => request('/api/auth/logout', { method: 'POST' }),

  /// 可见仓库列表。
  listRepos: (signal) => request('/api/repos', { signal }),

  /// 创建仓库。
  createRepo: (payload) => request('/api/repos', { method: 'POST', body: payload }),

  /// 仓库详情。
  getRepo: (owner, repo, signal) => request(repoBase(owner, repo), { signal }),

  /// 更新仓库名称、描述、LOGO、主页、主题与可见性。
  updateRepo: (owner, repo, payload) =>
    request(repoBase(owner, repo), { method: 'PATCH', body: payload }),

  /// 上传项目 LOGO，成功后仓库的 logo_url 指向本站地址。
  uploadRepoLogo: (owner, repo, dataUrl) =>
    request(`${repoBase(owner, repo)}/logo`, {
      method: 'POST',
      body: { data_url: dataUrl },
    }),

  /// 删除仓库。
  deleteRepo: (owner, repo) =>
    request(repoBase(owner, repo), { method: 'DELETE' }),

  /// 分支列表。
  branches: (owner, repo, signal) => request(`${repoBase(owner, repo)}/branches`, { signal }),

  /// 标签列表。
  tags: (owner, repo, signal) => request(`${repoBase(owner, repo)}/tags`, { signal }),

  /// 发行列表。
  releases: (owner, repo, signal) =>
    request(`${repoBase(owner, repo)}/releases`, { signal }),

  /// 单个发行。
  release: (owner, repo, tag, signal) =>
    request(`${repoBase(owner, repo)}/releases/${encodePath(tag)}`, { signal }),

  /// 创建发行。
  createRelease: (owner, repo, payload) =>
    request(`${repoBase(owner, repo)}/releases`, { method: 'POST', body: payload }),

  /// 更新发行。
  updateRelease: (owner, repo, tag, payload) =>
    request(`${repoBase(owner, repo)}/releases/${encodePath(tag)}`, {
      method: 'PATCH',
      body: payload,
    }),

  /// 删除发行。
  deleteRelease: (owner, repo, tag) =>
    request(`${repoBase(owner, repo)}/releases/${encodePath(tag)}`, { method: 'DELETE' }),

  /// 贡献者列表。
  contributors: (owner, repo, { ref } = {}, signal) =>
    request(withQuery(`${repoBase(owner, repo)}/contributors`, { ref }), { signal }),

  /// 语言占比。
  languages: (owner, repo, { ref } = {}, signal) =>
    request(withQuery(`${repoBase(owner, repo)}/languages`, { ref }), { signal }),

  /// 按路径关键字搜索文件。
  searchFiles: (owner, repo, { ref, q, limit = 20 } = {}, signal) =>
    request(withQuery(`${repoBase(owner, repo)}/files`, { ref, q, limit }), { signal }),

  /// 提交列表。
  commits: (owner, repo, { ref, skip = 0, limit = 30 } = {}, signal) =>
    request(withQuery(`${repoBase(owner, repo)}/commits`, { ref, skip, limit }), { signal }),

  /// 目录内容。
  tree: (owner, repo, { ref, path = '' } = {}, signal) => {
    const suffix = path ? `/${path}` : '';
    return request(withQuery(`${repoBase(owner, repo)}/tree${suffix}`, { ref }), { signal });
  },

  /// 文件内容。
  blob: (owner, repo, { ref, path }, signal) =>
    request(withQuery(`${repoBase(owner, repo)}/blob/${path}`, { ref }), { signal }),

  /// README。
  readme: (owner, repo, { ref } = {}, signal) =>
    request(withQuery(`${repoBase(owner, repo)}/readme`, { ref }), { signal }),

  /// 单个提交的改动。
  commitDiff: (owner, repo, { ref, context, path, hunks } = {}, signal) =>
    request(withQuery(`${repoBase(owner, repo)}/commit-diff`, { ref, context, path, hunks }), {
      signal,
    }),

  /// 两个提交之间的改动。
  compare: (owner, repo, { from, to, context, path, hunks, mergeBase } = {}, signal) =>
    request(
      withQuery(`${repoBase(owner, repo)}/compare`, {
        from,
        to,
        context,
        path,
        hunks,
        merge_base: mergeBase ? true : undefined,
      }),
      { signal },
    ),

  /// Token 列表。
  listTokens: (signal) => request('/api/tokens', { signal }),

  /// 创建 Token。
  createToken: (payload) => request('/api/tokens', { method: 'POST', body: payload }),

  /// 删除 Token。
  deleteToken: (id) => request(`/api/tokens/${encodeURIComponent(id)}`, { method: 'DELETE' }),

  /// 管理员概览。
  adminOverview: (signal) => request('/api/admin/overview', { signal }),

  /// 管理员站点设置。
  adminSettings: (signal) => request('/api/admin/settings', { signal }),

  /// 修改管理员站点设置。
  adminUpdateSettings: (payload) =>
    request('/api/admin/settings', { method: 'PATCH', body: payload }),

  /// 管理员用户列表。
  adminUsers: (signal) => request('/api/admin/users', { signal }),

  /// 修改用户管理员或禁用状态。
  adminUpdateUser: (id, payload) =>
    request(`/api/admin/users/${encodeURIComponent(id)}`, { method: 'PATCH', body: payload }),

  /// 管理员仓库列表。
  adminRepos: (signal) => request('/api/admin/repos', { signal }),

  /// 管理员删除仓库。
  adminDeleteRepo: (owner, repo) =>
    request(`/api/admin/repos/${encodeURIComponent(owner)}/${encodeURIComponent(repo)}`, {
      method: 'DELETE',
    }),

  /// 管理员审计日志。
  adminAudit: (limit = 50, signal) =>
    request(withQuery('/api/admin/audit', { limit }), { signal }),
};
