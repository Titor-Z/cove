// 界面主题状态：本地缓存用于首屏，账号偏好用于跨设备同步。

import { api } from './api.js';

/// 本地缓存键。
const STORAGE_KEY = 'forge-theme';

/// 合法主题值。
const MODES = ['auto', 'light', 'dark'];

/// 跟随系统时监听媒体查询。
const media =
  typeof window !== 'undefined'
    ? window.matchMedia('(prefers-color-scheme: dark)')
    : null;

/// 规范化主题值。
function normalize(mode) {
  return MODES.includes(mode) ? mode : 'auto';
}

/// 计算实际生效的明暗。
function resolve(mode) {
  return mode === 'dark' || (mode === 'auto' && Boolean(media?.matches)) ? 'dark' : 'light';
}

/// 读取本地缓存，默认自动。
function cachedMode() {
  if (typeof window === 'undefined') return 'auto';
  try {
    return normalize(window.localStorage.getItem(STORAGE_KEY));
  } catch {
    return 'auto';
  }
}

/// 全局主题状态。
export const theme = $state({
  mode: cachedMode(),
});

/// 只应用到本地 DOM 与缓存，不访问后端。
export function applyLocal(mode) {
  const next = normalize(mode);
  theme.mode = next;
  if (typeof document !== 'undefined') {
    // 与 data-theme 同步 color-scheme，原生滚动条与表单控件才会跟随主题。
    const resolved = resolve(next);
    document.documentElement.dataset.theme = resolved;
    document.documentElement.style.colorScheme = resolved;
  }
  try {
    window.localStorage.setItem(STORAGE_KEY, next);
  } catch {
    // 隐私模式下缓存失败不影响本次使用。
  }
}

/// 应用账号主题，不写回后端。
export function adoptUserTheme(mode) {
  applyLocal(mode ?? 'auto');
}

/// 应用主题并同步到账号。
export async function saveTheme(mode) {
  applyLocal(mode);
  return api.updateTheme({ theme: normalize(mode) });
}

/// 初始化主题监听，应用启动时调用一次。
export function initTheme() {
  applyLocal(theme.mode);

  if (!media) return;
  media.addEventListener('change', () => {
    if (theme.mode === 'auto') applyLocal('auto');
  });
}
