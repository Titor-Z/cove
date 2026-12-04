// 界面状态：记录侧栏收起状态并持久化到本地。
const KEY = 'forge-sidebar-collapsed';

/// 读取本地侧栏状态。
function readCollapsed() {
  if (typeof window === 'undefined') return false;
  try {
    return window.localStorage.getItem(KEY) === '1';
  } catch {
    return false;
  }
}

/// 全局界面状态。
export const ui = $state({
  sidebarCollapsed: readCollapsed(),
});

/// 切换侧栏收起状态。
export function toggleSidebar() {
  ui.sidebarCollapsed = !ui.sidebarCollapsed;
  try {
    if (ui.sidebarCollapsed) window.localStorage.setItem(KEY, '1');
    else window.localStorage.removeItem(KEY);
  } catch {
    // 本地存储不可用时仅保留内存状态。
  }
}
