// 登录会话状态。

import { api } from './api.js';
import { adoptUserTheme } from './theme.svelte.js';

/// 全局会话状态。
export const session = $state({
  loading: true,
  user: null,
});

/// 加载当前会话，仅首次挂载时调用。
export async function loadSession() {
  try {
    const data = await api.me();
    session.user = data.user;
    if (data.user) adoptUserTheme(data.user.theme);
  } catch {
    session.user = null;
  } finally {
    session.loading = false;
  }
}

/// 登录后写入会话状态。
export function applyUser(user) {
  session.user = user;
  if (user) adoptUserTheme(user.theme);
}

/// 清除本地会话状态。
export function clearUser() {
  session.user = null;
}

/// 注销并回到首页。
export async function signOut() {
  try {
    await api.logout();
  } finally {
    clearUser();
  }
}
